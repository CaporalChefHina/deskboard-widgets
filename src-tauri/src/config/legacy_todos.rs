//! Reads the todo markdown of config v6 and before (`widget.todos`): lists split by `---`
//! lines carrying `icon:`, `name:` and `color:` attributes, tasks written `- [ ] text`.
//! Used once, by the migration to tasks modules (v7). Mirrors `src/lib/todos/document.ts`.

/// One task of a legacy list. Lines indented under it become its description.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LegacyTask {
    pub title: String,
    pub description: String,
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LegacyList {
    pub name: String,
    pub icon: String,
    pub color: String,
    pub tasks: Vec<LegacyTask>,
    /// Lines that are neither tasks nor indented under one (headings, notes…).
    pub notes: Vec<String>,
}

fn separator_attributes(line: &str) -> Option<&str> {
    let rest = line.trim_end().strip_prefix("---")?;
    if rest.is_empty() {
        return Some("");
    }
    rest.starts_with([' ', '\t']).then(|| rest.trim())
}

fn fence_of(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let marker = trimmed.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let run = trimmed.chars().take_while(|c| *c == marker).count();
    (run >= 3).then(|| &trimmed[..run])
}

/// `key:value` and `key:"quoted value"` pairs of a separator line.
fn attributes(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = text.trim();
    while let Some(colon) = rest.find(':') {
        let key = rest[..colon].trim().to_owned();
        let after = &rest[colon + 1..];
        let (value, next) = if let Some(quoted) = after.strip_prefix('"') {
            let mut value = String::new();
            let mut chars = quoted.char_indices();
            let mut end = quoted.len();
            while let Some((i, c)) = chars.next() {
                match c {
                    '\\' => {
                        if let Some((_, escaped)) = chars.next() {
                            value.push(escaped);
                        }
                    }
                    '"' => {
                        end = i + 1;
                        break;
                    }
                    _ => value.push(c),
                }
            }
            (value, &quoted[end.min(quoted.len())..])
        } else {
            let end = after.find(char::is_whitespace).unwrap_or(after.len());
            (after[..end].to_owned(), &after[end..])
        };
        if let Some(word) = key.split_whitespace().last() {
            out.push((word.to_owned(), value));
        }
        rest = next.trim_start();
    }
    out
}

/// `- [ ] text` / `* [x] text`: whether it is done, and its text.
fn task_of(line: &str) -> Option<(bool, String)> {
    let trimmed = line.trim_start();
    let rest = trimmed
        .strip_prefix("- [")
        .or_else(|| trimmed.strip_prefix("* ["))
        .or_else(|| trimmed.strip_prefix("+ ["))?;
    let mut chars = rest.chars();
    let mark = chars.next()?;
    let rest = chars.as_str().strip_prefix(']')?;
    let done = match mark {
        ' ' => false,
        'x' | 'X' => true,
        _ => return None,
    };
    Some((done, rest.trim().to_owned()))
}

/// The lists of a legacy todo document, the default list (before any `---`) first. Empty
/// lists are kept only when they were named.
pub fn parse(text: &str) -> Vec<LegacyList> {
    let mut lists = vec![LegacyList::default()];
    let mut fence: Option<String> = None;
    for raw in text.lines() {
        let line = raw.trim_end_matches('\r');
        if fence.is_none()
            && let Some(attrs) = separator_attributes(line)
        {
            let mut list = LegacyList::default();
            for (key, value) in attributes(attrs) {
                match key.as_str() {
                    "name" => list.name = value,
                    "icon" => list.icon = value,
                    "color" => list.color = value,
                    _ => {}
                }
            }
            lists.push(list);
            continue;
        }
        let current = lists.last_mut().expect("there is always a list");
        if let Some(marker) = fence_of(line) {
            match &fence {
                None => fence = Some(marker.to_owned()),
                Some(open) if marker.starts_with(open.as_str()) => fence = None,
                _ => {}
            }
        } else if fence.is_none()
            && let Some((done, title)) = task_of(line)
        {
            current.tasks.push(LegacyTask {
                title,
                description: String::new(),
                done,
            });
            continue;
        }
        let indented = line.starts_with([' ', '\t']) || fence.is_some();
        match current.tasks.last_mut() {
            Some(task) if indented || (!line.trim().is_empty() && fence.is_some()) => {
                if !task.description.is_empty() {
                    task.description.push('\n');
                }
                task.description.push_str(line.trim_start());
            }
            _ if !line.trim().is_empty() => current.notes.push(line.to_owned()),
            _ => {}
        }
    }
    let first_is_blank = lists[0].tasks.is_empty() && lists[0].notes.is_empty();
    if first_is_blank && lists.len() > 1 {
        lists.remove(0);
    }
    lists
}

/// The Papicons name for a lucide icon of the old list editor.
pub fn papicon_for(lucide: &str) -> &'static str {
    match lucide {
        "rocket" | "lightbulb" => "sparkles",
        "bug" => "alert-circle",
        "star" => "star",
        "flag" => "bookmark",
        "wrench" => "gears",
        "book-open" => "newspaper",
        "palette" => "palette",
        _ => "tasks",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_lists_and_reads_their_attributes() {
        let text = "- [ ] a\n- [x] b\n--- icon:rocket name:\"Back end\" color:#ff6b6b\n- [ ] c\n";
        let lists = parse(text);
        assert_eq!(lists.len(), 2);
        assert_eq!(lists[0].tasks.len(), 2);
        assert!(lists[0].tasks[1].done);
        assert_eq!(lists[1].name, "Back end");
        assert_eq!(lists[1].icon, "rocket");
        assert_eq!(lists[1].color, "#ff6b6b");
        assert_eq!(lists[1].tasks[0].title, "c");
    }

    #[test]
    fn indented_lines_become_the_task_description() {
        let lists = parse("- [ ] Deploy\n  run `npm run build`\n  then upload\n- [x] Done\n");
        assert_eq!(
            lists[0].tasks[0].description,
            "run `npm run build`\nthen upload"
        );
        assert_eq!(lists[0].tasks[1].description, "");
    }

    #[test]
    fn a_separator_inside_a_code_block_is_not_a_list() {
        let lists = parse("- [ ] a\n  ```\n  ---\n  ```\n");
        assert_eq!(lists.len(), 1);
        assert!(lists[0].tasks[0].description.contains("---"));
    }

    #[test]
    fn other_lines_are_kept_as_notes_and_an_empty_default_list_is_dropped() {
        let lists = parse("--- name:A\n# Title\n- [ ] a\n");
        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].notes, vec!["# Title".to_owned()]);
    }

    #[test]
    fn old_icons_map_to_papicons() {
        assert_eq!(papicon_for("rocket"), "sparkles");
        assert_eq!(papicon_for("list-todo"), "tasks");
        assert_eq!(papicon_for("unknown"), "tasks");
    }
}
