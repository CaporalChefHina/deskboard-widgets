//! The tools Claude can call through MCP, on the config itself (pure, tested): list the
//! widgets and their task categories, and add, change, check or remove tasks. Nothing
//! here reaches secrets, actions or the network.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::Config;
use crate::config::schema::{Module, ModuleKind, Task, Widget, new_id};

/// A tool's answer, or a message telling Claude what went wrong.
pub type ToolResult = Result<Value, String>;

/// Name and description of each tool, with the JSON Schema of its arguments.
pub fn definitions() -> Value {
    let widget = json!({
        "type": "string",
        "description": "The widget's id, or its name (case ignored)."
    });
    let module = json!({
        "type": "string",
        "description": "The id of a tasks module (a category), or its name. May be left out when the widget has only one tasks module."
    });
    json!([
        {
            "name": "list_widgets",
            "description": "List the Deskboard widgets (one per project) with their task categories and how many tasks each holds.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "list_tasks",
            "description": "List the tasks of a widget, by category, with their id, title, markdown description and whether they are done.",
            "inputSchema": {
                "type": "object",
                "properties": { "widget": widget, "module": module },
                "required": ["widget"]
            },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "add_task",
            "description": "Add an open task at the end of a category of a widget. The widget shows it at once.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "widget": widget,
                    "module": module,
                    "title": { "type": "string", "description": "One line." },
                    "description": { "type": "string", "description": "Optional, in markdown." }
                },
                "required": ["widget", "title"]
            }
        },
        {
            "name": "update_task",
            "description": "Change a task: its title, its markdown description, or whether it is done.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "task": { "type": "string", "description": "The task's id (from list_tasks)." },
                    "title": { "type": "string" },
                    "description": { "type": "string" },
                    "done": { "type": "boolean" }
                },
                "required": ["task"]
            }
        },
        {
            "name": "delete_task",
            "description": "Remove a task for good.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "task": { "type": "string", "description": "The task's id (from list_tasks)." }
                },
                "required": ["task"]
            },
            "annotations": { "destructiveHint": true }
        }
    ])
}

/// Whether a tool only reads the config (no save needed).
pub fn is_read_only(name: &str) -> bool {
    matches!(name, "list_widgets" | "list_tasks")
}

/// Runs a tool on `config`. `now` (ms since the epoch) dates a task checked as done.
pub fn call(name: &str, args: &Value, config: &mut Config, now: u64) -> ToolResult {
    match name {
        "list_widgets" => Ok(list_widgets(config)),
        "list_tasks" => list_tasks(config, parse(args)?),
        "add_task" => add_task(config, parse(args)?),
        "update_task" => update_task(config, parse(args)?, now),
        "delete_task" => delete_task(config, parse(args)?),
        _ => Err(format!("Unknown tool: {name}.")),
    }
}

fn parse<T: for<'de> Deserialize<'de>>(args: &Value) -> Result<T, String> {
    let args = if args.is_null() {
        json!({})
    } else {
        args.clone()
    };
    serde_json::from_value(args).map_err(|e| format!("Invalid arguments: {e}."))
}

#[derive(Deserialize)]
struct ListTasks {
    widget: String,
    module: Option<String>,
}

#[derive(Deserialize)]
struct AddTask {
    widget: String,
    module: Option<String>,
    title: String,
    #[serde(default)]
    description: String,
}

#[derive(Deserialize)]
struct UpdateTask {
    task: String,
    title: Option<String>,
    description: Option<String>,
    done: Option<bool>,
}

#[derive(Deserialize)]
struct DeleteTask {
    task: String,
}

/// The name of a category as the widget shows it.
fn category_name(module: &Module) -> &str {
    if module.title.trim().is_empty() {
        "Tâches"
    } else {
        module.title.trim()
    }
}

fn task_modules(widget: &Widget) -> impl Iterator<Item = &Module> {
    widget
        .modules
        .iter()
        .filter(|m| m.kind == ModuleKind::Todos)
}

fn list_widgets(config: &Config) -> Value {
    let widgets: Vec<Value> = config
        .widgets
        .iter()
        .map(|w| {
            let categories: Vec<Value> = task_modules(w)
                .map(|m| {
                    json!({
                        "module": m.id,
                        "name": category_name(m),
                        "open": m.tasks.iter().filter(|t| !t.done).count(),
                        "done": m.tasks.iter().filter(|t| t.done).count(),
                    })
                })
                .collect();
            json!({ "widget": w.id, "name": w.name, "categories": categories })
        })
        .collect();
    json!({ "widgets": widgets })
}

fn find_widget<'a>(config: &'a mut Config, key: &str) -> Result<&'a mut Widget, String> {
    let key = key.trim();
    let index = config
        .widgets
        .iter()
        .position(|w| w.id == key)
        .or_else(|| {
            config
                .widgets
                .iter()
                .position(|w| w.name.trim().eq_ignore_ascii_case(key))
        })
        .ok_or_else(|| format!("No widget named or with id \"{key}\". Call list_widgets."))?;
    Ok(&mut config.widgets[index])
}

/// The tasks module named by `key` (id or name), or the only one of the widget.
fn find_module<'a>(widget: &'a mut Widget, key: Option<&str>) -> Result<&'a mut Module, String> {
    let ids: Vec<(String, String)> = task_modules(widget)
        .map(|m| (m.id.clone(), category_name(m).to_owned()))
        .collect();
    let id = match key.map(str::trim) {
        Some(key) => ids
            .iter()
            .find(|(id, _)| id == key)
            .or_else(|| ids.iter().find(|(_, name)| name.eq_ignore_ascii_case(key)))
            .map(|(id, _)| id.clone())
            .ok_or_else(|| format!("No tasks module \"{key}\" in \"{}\".", widget.name))?,
        None => match ids.as_slice() {
            [(id, _)] => id.clone(),
            [] => {
                return Err(format!(
                    "The widget \"{}\" has no tasks module.",
                    widget.name
                ));
            }
            _ => {
                let names: Vec<&str> = ids.iter().map(|(_, n)| n.as_str()).collect();
                return Err(format!(
                    "The widget \"{}\" has several task categories ({}): say which one with \"module\".",
                    widget.name,
                    names.join(", ")
                ));
            }
        },
    };
    widget
        .modules
        .iter_mut()
        .find(|m| m.id == id)
        .ok_or_else(|| "Tasks module not found.".to_owned())
}

fn task_json(task: &Task) -> Value {
    let mut value = json!({
        "task": task.id,
        "title": task.title,
        "done": task.done,
    });
    if !task.description.is_empty() {
        value["description"] = json!(task.description);
    }
    if let Some(ticket) = &task.ticket {
        value["ticket"] = json!(ticket.url);
    }
    value
}

fn list_tasks(config: &mut Config, args: ListTasks) -> ToolResult {
    let widget = find_widget(config, &args.widget)?;
    let modules: Vec<&Module> = match &args.module {
        Some(key) => {
            let id = find_module(widget, Some(key))?.id.clone();
            widget.modules.iter().filter(|m| m.id == id).collect()
        }
        None => task_modules(widget).collect(),
    };
    let categories: Vec<Value> = modules
        .into_iter()
        .map(|m| {
            json!({
                "module": m.id,
                "name": category_name(m),
                "tasks": m.tasks.iter().map(task_json).collect::<Vec<_>>(),
            })
        })
        .collect();
    Ok(json!({ "widget": widget.id, "name": widget.name, "categories": categories }))
}

fn add_task(config: &mut Config, args: AddTask) -> ToolResult {
    let title = args.title.trim();
    if title.is_empty() {
        return Err("A task needs a title.".to_owned());
    }
    let widget = find_widget(config, &args.widget)?;
    let module = find_module(widget, args.module.as_deref())?;
    let task = Task {
        id: new_id(),
        title: title.to_owned(),
        description: args.description,
        done: false,
        done_at: None,
        ticket: None,
    };
    let value = task_json(&task);
    module.tasks.push(task);
    Ok(value)
}

fn find_task<'a>(config: &'a mut Config, id: &str) -> Result<&'a mut Task, String> {
    let id = id.trim();
    config
        .widgets
        .iter_mut()
        .flat_map(|w| w.modules.iter_mut())
        .flat_map(|m| m.tasks.iter_mut())
        .find(|t| t.id == id)
        .ok_or_else(|| format!("No task with id \"{id}\". Call list_tasks."))
}

fn update_task(config: &mut Config, args: UpdateTask, now: u64) -> ToolResult {
    let task = find_task(config, &args.task)?;
    if let Some(title) = args.title {
        let title = title.trim();
        if title.is_empty() {
            return Err("A task needs a title.".to_owned());
        }
        task.title = title.to_owned();
    }
    if let Some(description) = args.description {
        task.description = description;
    }
    if let Some(done) = args.done
        && done != task.done
    {
        task.done = done;
        task.done_at = done.then_some(now);
    }
    Ok(task_json(task))
}

fn delete_task(config: &mut Config, args: DeleteTask) -> ToolResult {
    let id = args.task.trim();
    for module in config.widgets.iter_mut().flat_map(|w| w.modules.iter_mut()) {
        if let Some(index) = module.tasks.iter().position(|t| t.id == id) {
            let task = module.tasks.remove(index);
            return Ok(json!({ "deleted": task.id, "title": task.title }));
        }
    }
    Err(format!("No task with id \"{id}\". Call list_tasks."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Config {
        let mut config = Config::default();
        let mut widget = Widget::new("Deck", &config.settings.widget_defaults, 0.0, 0.0);
        widget.id = "w1".into();
        widget.modules = vec![
            Module::new(ModuleKind::Todos),
            Module::new(ModuleKind::Todos),
        ];
        widget.modules[0].id = "m1".into();
        widget.modules[1].id = "m2".into();
        widget.modules[1].title = "Bugs".into();
        config.widgets.push(widget);
        config
    }

    fn run(config: &mut Config, name: &str, args: Value) -> ToolResult {
        call(name, &args, config, 1_000)
    }

    #[test]
    fn every_tool_has_a_definition_and_an_object_schema() {
        let defs = definitions();
        let names: Vec<&str> = defs
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "list_widgets",
                "list_tasks",
                "add_task",
                "update_task",
                "delete_task"
            ]
        );
        for def in defs.as_array().unwrap() {
            assert_eq!(def["inputSchema"]["type"], "object");
        }
    }

    #[test]
    fn lists_widgets_with_their_categories() {
        let mut config = config();
        let out = run(&mut config, "list_widgets", Value::Null).unwrap();
        assert_eq!(out["widgets"][0]["name"], "Deck");
        assert_eq!(out["widgets"][0]["categories"][0]["name"], "Tâches");
        assert_eq!(out["widgets"][0]["categories"][1]["name"], "Bugs");
    }

    #[test]
    fn adds_a_task_by_widget_and_category_names() {
        let mut config = config();
        let out = run(
            &mut config,
            "add_task",
            json!({ "widget": "deck", "module": "bugs", "title": "  Fix it ", "description": "**now**" }),
        )
        .unwrap();
        assert_eq!(out["title"], "Fix it");
        let task = &config.widgets[0].modules[1].tasks[0];
        assert_eq!(
            (task.title.as_str(), task.description.as_str()),
            ("Fix it", "**now**")
        );
        assert!(!task.done);
    }

    #[test]
    fn asks_which_category_when_there_are_several() {
        let mut config = config();
        let err = run(
            &mut config,
            "add_task",
            json!({ "widget": "w1", "title": "x" }),
        )
        .unwrap_err();
        assert!(err.contains("Tâches, Bugs"), "{err}");
        config.widgets[0].modules.remove(1);
        run(
            &mut config,
            "add_task",
            json!({ "widget": "w1", "title": "x" }),
        )
        .unwrap();
        assert_eq!(config.widgets[0].modules[0].tasks.len(), 1);
    }

    #[test]
    fn checks_renames_and_deletes_a_task() {
        let mut config = config();
        let added = run(
            &mut config,
            "add_task",
            json!({ "widget": "w1", "module": "m1", "title": "a" }),
        )
        .unwrap();
        let id = added["task"].as_str().unwrap().to_owned();

        run(
            &mut config,
            "update_task",
            json!({ "task": id, "done": true, "title": "b" }),
        )
        .unwrap();
        let task = &config.widgets[0].modules[0].tasks[0];
        assert_eq!(
            (task.title.as_str(), task.done, task.done_at),
            ("b", true, Some(1_000))
        );

        run(
            &mut config,
            "update_task",
            json!({ "task": id, "done": false }),
        )
        .unwrap();
        assert_eq!(config.widgets[0].modules[0].tasks[0].done_at, None);

        let listed = run(
            &mut config,
            "list_tasks",
            json!({ "widget": "w1", "module": "m1" }),
        )
        .unwrap();
        assert_eq!(listed["categories"][0]["tasks"][0]["title"], "b");

        run(&mut config, "delete_task", json!({ "task": id })).unwrap();
        assert!(config.widgets[0].modules[0].tasks.is_empty());
    }

    #[test]
    fn explains_bad_requests() {
        let mut config = config();
        assert!(
            run(
                &mut config,
                "add_task",
                json!({ "widget": "nope", "title": "x" })
            )
            .is_err()
        );
        assert!(
            run(
                &mut config,
                "add_task",
                json!({ "widget": "w1", "module": "m1", "title": " " })
            )
            .is_err()
        );
        assert!(run(&mut config, "update_task", json!({ "task": "nope" })).is_err());
        assert!(
            run(&mut config, "add_task", json!({}))
                .unwrap_err()
                .starts_with("Invalid arguments")
        );
        assert!(run(&mut config, "launch", json!({})).is_err());
        assert!(is_read_only("list_tasks") && !is_read_only("add_task"));
    }
}
