//! The Linear queries Deskboard needs, with pagination, and the pure aggregation of
//! issues into progress per milestone.
//!
//! Schema checked against Linear's SDK `schema.graphql`: `Project.projectMilestones`
//! (`id`, `name`, `sortOrder`), `Project.issues`, `Issue.state.type` (a string:
//! triage, backlog, unstarted, started, completed, canceled, duplicate) and
//! `Issue.projectMilestone`. Pages are 100 items (default 50, no documented maximum).

use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::client::{LinearClient, LinearError};

pub const PAGE_SIZE: u32 = 100;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Milestone {
    pub id: String,
    pub name: String,
    pub sort_order: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueState {
    /// Workflow state type: completed, canceled, started…
    pub state_type: String,
    pub milestone_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    has_next_page: bool,
    end_cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Connection<T> {
    nodes: Vec<T>,
    page_info: PageInfo,
}

/// Follows `pageInfo` until the last page. `select` extracts the connection from a page.
async fn paginate<P, T>(
    client: &LinearClient,
    key: &str,
    query: &str,
    mut variables: serde_json::Value,
    select: impl Fn(P) -> Option<Connection<T>>,
) -> Result<Vec<T>, LinearError>
where
    P: serde::de::DeserializeOwned,
{
    let mut all = Vec::new();
    let mut after: Option<String> = None;
    loop {
        variables["first"] = json!(PAGE_SIZE);
        variables["after"] = json!(after);
        let page: P = client.query(key, query, variables.clone()).await?;
        let connection =
            select(page).ok_or_else(|| LinearError::Api("project not found".into()))?;
        all.extend(connection.nodes);
        match (
            connection.page_info.has_next_page,
            connection.page_info.end_cursor,
        ) {
            (true, Some(cursor)) => after = Some(cursor),
            _ => return Ok(all),
        }
    }
}

/// Every non-archived project of the workspace, sorted by name.
pub async fn list_projects(
    client: &LinearClient,
    key: &str,
) -> Result<Vec<ProjectSummary>, LinearError> {
    #[derive(Deserialize)]
    struct Page {
        projects: Connection<ProjectSummary>,
    }
    const QUERY: &str = "query Projects($first: Int, $after: String) {
        projects(first: $first, after: $after) {
            nodes { id name }
            pageInfo { hasNextPage endCursor }
        }
    }";
    let mut projects = paginate(client, key, QUERY, json!({}), |p: Page| Some(p.projects)).await?;
    projects.sort_by_key(|p| p.name.to_lowercase());
    Ok(projects)
}

/// Milestones and issue states of one project.
pub async fn fetch_project(
    client: &LinearClient,
    key: &str,
    project_id: &str,
) -> Result<(Vec<Milestone>, Vec<IssueState>), LinearError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct MilestonesPage {
        project: Option<MilestonesProject>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct MilestonesProject {
        project_milestones: Connection<Milestone>,
    }
    const MILESTONES: &str = "query Milestones($id: String!, $first: Int, $after: String) {
        project(id: $id) {
            projectMilestones(first: $first, after: $after) {
                nodes { id name sortOrder }
                pageInfo { hasNextPage endCursor }
            }
        }
    }";

    #[derive(Deserialize)]
    struct IssuesPage {
        project: Option<IssuesProject>,
    }
    #[derive(Deserialize)]
    struct IssuesProject {
        issues: Connection<IssueNode>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct IssueNode {
        state: StateNode,
        project_milestone: Option<IdNode>,
        /// In Linear's trash (deleted, kept 30 days before it goes for good).
        #[serde(default)]
        trashed: Option<bool>,
        #[serde(default)]
        archived_at: Option<String>,
    }
    #[derive(Deserialize)]
    struct StateNode {
        #[serde(rename = "type")]
        kind: String,
    }
    #[derive(Deserialize)]
    struct IdNode {
        id: String,
    }
    const ISSUES: &str = "query Issues($id: String!, $first: Int, $after: String) {
        project(id: $id) {
            issues(first: $first, after: $after, includeArchived: false) {
                nodes { state { type } projectMilestone { id } trashed archivedAt }
                pageInfo { hasNextPage endCursor }
            }
        }
    }";

    let vars = json!({ "id": project_id });
    let milestones = paginate(
        client,
        key,
        MILESTONES,
        vars.clone(),
        |p: MilestonesPage| p.project.map(|p| p.project_milestones),
    )
    .await?;
    let issues = paginate(client, key, ISSUES, vars, |p: IssuesPage| {
        p.project.map(|p| p.issues)
    })
    .await?
    .into_iter()
    // Deleted or archived issues are no longer part of the project's progress, even if
    // Linear still returns them.
    .filter(|n| n.trashed != Some(true) && n.archived_at.is_none())
    .map(|n| IssueState {
        state_type: n.state.kind,
        milestone_id: n.project_milestone.map(|m| m.id),
    })
    .collect();
    Ok((milestones, issues))
}

/// Done and total issues of one milestone (or of the issues without one).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MilestoneProgress {
    /// `None` for the issues without a milestone.
    pub id: Option<String>,
    pub name: String,
    pub done: u32,
    pub total: u32,
}

/// Progress of a project: one entry per milestone in Linear's order, then the issues
/// without a milestone (if any).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProjectProgress {
    pub milestones: Vec<MilestoneProgress>,
    pub done: u32,
    pub total: u32,
}

/// A created issue: its identifier (`ENG-12`) and address.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CreatedIssue {
    pub identifier: String,
    pub url: String,
}

/// Creates an issue in a project, in the project's first team (an issue needs a team).
/// Two requests: the team, then the creation.
pub async fn create_issue(
    client: &LinearClient,
    key: &str,
    project_id: &str,
    title: &str,
    description: &str,
) -> Result<CreatedIssue, LinearError> {
    #[derive(Deserialize)]
    struct TeamsPage {
        project: Option<TeamsProject>,
    }
    #[derive(Deserialize)]
    struct TeamsProject {
        teams: Nodes,
    }
    #[derive(Deserialize)]
    struct Nodes {
        nodes: Vec<TeamNode>,
    }
    #[derive(Deserialize)]
    struct TeamNode {
        id: String,
    }
    const TEAMS: &str = "query ProjectTeams($id: String!) {
        project(id: $id) { teams(first: 1) { nodes { id } } }
    }";
    let page: TeamsPage = client
        .query(key, TEAMS, json!({ "id": project_id }))
        .await?;
    let team = page
        .project
        .and_then(|p| p.teams.nodes.into_iter().next())
        .ok_or_else(|| LinearError::Api("project not found or without a team".into()))?;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Created {
        issue_create: Payload,
    }
    #[derive(Deserialize)]
    struct Payload {
        success: bool,
        issue: Option<CreatedIssue>,
    }
    const CREATE: &str = "mutation CreateIssue($input: IssueCreateInput!) {
        issueCreate(input: $input) { success issue { identifier url } }
    }";
    let mut input = json!({ "teamId": team.id, "projectId": project_id, "title": title });
    if !description.is_empty() {
        input["description"] = json!(description);
    }
    let created: Created = client.query(key, CREATE, json!({ "input": input })).await?;
    match created.issue_create {
        Payload {
            success: true,
            issue: Some(issue),
        } => Ok(issue),
        _ => Err(LinearError::Api("the issue was not created".into())),
    }
}

/// `completed` counts as done; `canceled` and `duplicate` are left out entirely.
pub fn aggregate(
    milestones: &[Milestone],
    issues: &[IssueState],
    no_milestone_name: &str,
) -> ProjectProgress {
    let mut ordered: Vec<&Milestone> = milestones.iter().collect();
    ordered.sort_by(|a, b| a.sort_order.total_cmp(&b.sort_order));
    let mut entries: Vec<MilestoneProgress> = ordered
        .iter()
        .map(|m| MilestoneProgress {
            id: Some(m.id.clone()),
            name: m.name.clone(),
            done: 0,
            total: 0,
        })
        .collect();
    let mut loose = MilestoneProgress {
        id: None,
        name: no_milestone_name.to_owned(),
        done: 0,
        total: 0,
    };
    for issue in issues {
        if matches!(issue.state_type.as_str(), "canceled" | "duplicate") {
            continue;
        }
        let entry = issue
            .milestone_id
            .as_ref()
            .and_then(|id| entries.iter_mut().find(|e| e.id.as_ref() == Some(id)))
            .unwrap_or(&mut loose);
        entry.total += 1;
        if issue.state_type == "completed" {
            entry.done += 1;
        }
    }
    if loose.total > 0 {
        entries.push(loose);
    }
    let done = entries.iter().map(|e| e.done).sum();
    let total = entries.iter().map(|e| e.total).sum();
    ProjectProgress {
        milestones: entries,
        done,
        total,
    }
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::{body_string_contains, method};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    fn issue(state: &str, milestone: Option<&str>) -> IssueState {
        IssueState {
            state_type: state.into(),
            milestone_id: milestone.map(String::from),
        }
    }

    fn milestone(id: &str, name: &str, order: f64) -> Milestone {
        Milestone {
            id: id.into(),
            name: name.into(),
            sort_order: order,
        }
    }

    #[test]
    fn aggregates_per_milestone_in_linear_order() {
        let milestones = [milestone("b", "V2", 2.0), milestone("a", "V1", 1.0)];
        let issues = [
            issue("completed", Some("a")),
            issue("started", Some("a")),
            issue("completed", Some("b")),
            issue("canceled", Some("b")),
            issue("duplicate", Some("a")),
            issue("backlog", None),
            issue("completed", None),
            issue("triage", Some("gone")),
        ];
        let progress = aggregate(&milestones, &issues, "Sans palier");
        let summary: Vec<_> = progress
            .milestones
            .iter()
            .map(|m| (m.name.as_str(), m.done, m.total))
            .collect();
        assert_eq!(summary, [("V1", 1, 2), ("V2", 1, 1), ("Sans palier", 1, 3)]);
        assert_eq!((progress.done, progress.total), (3, 6));
    }

    #[test]
    fn no_loose_entry_when_every_issue_has_a_milestone() {
        let progress = aggregate(
            &[milestone("a", "V1", 0.0)],
            &[issue("started", Some("a"))],
            "x",
        );
        assert_eq!(progress.milestones.len(), 1);
    }

    #[test]
    fn empty_projects_have_no_progress() {
        assert_eq!(aggregate(&[], &[], "x"), ProjectProgress::default());
    }

    #[tokio::test]
    async fn follows_pagination_until_the_last_page() {
        let server = MockServer::start().await;
        let page = |ids: &[&str], next: Option<&str>| {
            json!({ "data": { "projects": {
                "nodes": ids.iter().map(|i| json!({ "id": i, "name": i.to_uppercase() })).collect::<Vec<_>>(),
                "pageInfo": { "hasNextPage": next.is_some(), "endCursor": next }
            }}})
        };
        Mock::given(method("POST"))
            .and(body_string_contains("\"after\":null"))
            .respond_with(ResponseTemplate::new(200).set_body_json(page(&["b", "a"], Some("c1"))))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(body_string_contains("\"after\":\"c1\""))
            .respond_with(ResponseTemplate::new(200).set_body_json(page(&["c"], None)))
            .mount(&server)
            .await;
        let client = LinearClient::new(server.uri());
        let names: Vec<_> = list_projects(&client, "k")
            .await
            .unwrap()
            .into_iter()
            .map(|p| p.name)
            .collect();
        assert_eq!(names, ["A", "B", "C"]);
    }

    #[tokio::test]
    async fn fetches_milestones_and_issue_states_of_a_project() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(body_string_contains("projectMilestones"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "data": { "project": {
                    "projectMilestones": {
                        "nodes": [{ "id": "m1", "name": "V1", "sortOrder": 1.5 }],
                        "pageInfo": { "hasNextPage": false, "endCursor": null }
                    }
                }}})),
            )
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(body_string_contains("projectMilestone {"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "project": {
                "issues": {
                    "nodes": [
                        { "state": { "type": "completed" }, "projectMilestone": { "id": "m1" } },
                        { "state": { "type": "started" }, "projectMilestone": null }
                    ],
                    "pageInfo": { "hasNextPage": false, "endCursor": null }
                }
            }}})))
            .mount(&server)
            .await;
        let client = LinearClient::new(server.uri());
        let (milestones, issues) = fetch_project(&client, "k", "p1").await.unwrap();
        assert_eq!(milestones, [milestone("m1", "V1", 1.5)]);
        assert_eq!(
            issues,
            [issue("completed", Some("m1")), issue("started", None)]
        );
    }

    #[tokio::test]
    async fn creates_an_issue_in_the_first_team_of_the_project() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(body_string_contains("ProjectTeams"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "data": { "project": {
                    "teams": { "nodes": [{ "id": "team1" }] }
                }}})),
            )
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(body_string_contains("issueCreate"))
            .and(body_string_contains("\"teamId\":\"team1\""))
            .and(body_string_contains("\"projectId\":\"p1\""))
            .and(body_string_contains("[Deskboard] Fix it"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {
                "issueCreate": { "success": true, "issue": {
                    "identifier": "ENG-12", "url": "https://linear.app/x/issue/ENG-12"
                }}
            }})))
            .expect(1)
            .mount(&server)
            .await;
        let client = LinearClient::new(server.uri());
        let created = create_issue(&client, "k", "p1", "[Deskboard] Fix it", "")
            .await
            .unwrap();
        assert_eq!(created.identifier, "ENG-12");
    }

    #[tokio::test]
    async fn a_project_without_a_team_cannot_get_issues() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "data": { "project": null } })),
            )
            .mount(&server)
            .await;
        let client = LinearClient::new(server.uri());
        assert!(matches!(
            create_issue(&client, "k", "gone", "t", "").await,
            Err(LinearError::Api(_))
        ));
    }

    #[tokio::test]
    async fn deleted_and_archived_issues_are_left_out() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(body_string_contains("projectMilestones"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "data": { "project": {
                    "projectMilestones": {
                        "nodes": [],
                        "pageInfo": { "hasNextPage": false, "endCursor": null }
                    }
                }}})),
            )
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(body_string_contains("trashed"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "project": {
                "issues": {
                    "nodes": [
                        { "state": { "type": "started" }, "projectMilestone": null, "trashed": null, "archivedAt": null },
                        { "state": { "type": "completed" }, "projectMilestone": null, "trashed": true, "archivedAt": "2026-12-06T10:00:00.000Z" },
                        { "state": { "type": "completed" }, "projectMilestone": null, "trashed": false, "archivedAt": "2026-12-01T10:00:00.000Z" }
                    ],
                    "pageInfo": { "hasNextPage": false, "endCursor": null }
                }
            }}})))
            .mount(&server)
            .await;
        let client = LinearClient::new(server.uri());
        let (_, issues) = fetch_project(&client, "k", "p1").await.unwrap();
        assert_eq!(issues, [issue("started", None)]);
    }

    #[tokio::test]
    async fn an_unknown_project_is_an_api_error() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "data": { "project": null } })),
            )
            .mount(&server)
            .await;
        let client = LinearClient::new(server.uri());
        assert!(matches!(
            fetch_project(&client, "k", "nope").await,
            Err(LinearError::Api(_))
        ));
    }
}
