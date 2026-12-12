//! Helpers for managing AGENTS.md Kanbus instructions.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::Path;

use crate::config_loader::load_project_configuration;
use crate::error::KanbusError;
use crate::file_io::get_configuration_path;
use crate::file_io::refresh_project_wiki_agents_file;
use crate::methodology_bundles::{
    load_built_in_methodology, load_selected_methodologies, render_methodology_document,
    render_selected_methodologies, RenderedMethodology,
};
use crate::models::ProjectConfiguration;
use crate::project_management_template::{
    default_project_management_template, default_project_management_template_filename,
};
use serde::Serialize;

const KANBUS_SECTION_HEADER: &str = "## Project management with Kanbus";
const KANBUS_SECTION_LINES: [&str; 10] = [
    KANBUS_SECTION_HEADER,
    "",
    "Use Kanbus for task management.",
    "Why: Kanbus task management is MANDATORY here; every task must live in Kanbus.",
    "When: Create/update the Kanbus task before coding; close it only after the change lands.",
    "How: See CONTRIBUTING_AGENT.md for the Kanbus workflow, hierarchy, status rules, priorities, command examples, and the mistakes to avoid. Never inspect project/ or issue JSON directly (including with cat or jq); use Kanbus commands only.",
    "Performance: Prefer kbs (Rust) when available; kanbus (Python) is equivalent but slower.",
    "Warning: Editing project/ directly violates The Way. Do not read or write anything in project/; work only through Kanbus.",
    "Git / PR policy: Rules for product-code commits, branch names, pull requests, and human approval live in this repository's AGENTS.md (outside this Kanbus section). CONTRIBUTING_AGENT.md covers Kanbus board mechanics such as `kbs commit`; follow AGENTS.md for product code and git workflow.",
    "",
];
const AGENTS_HEADER_LINES: [&str; 2] = ["# Agent Instructions", ""];
const PROJECT_MANAGEMENT_FILENAME: &str = "CONTRIBUTING_AGENT.md";
const MANAGED_SECTION_MAX_LEVEL: usize = 2;

#[derive(Debug, Clone)]
struct SectionMatch {
    start: usize,
    end: usize,
}

/// Ensure AGENTS.md exists and contains the Kanbus section.
///
/// # Arguments
/// * `root` - Repository root path
/// * `force` - Overwrite existing Kanbus section without prompting
///
/// # Errors
/// Returns `KanbusError::IssueOperation` if overwrite is required but not confirmed.
pub fn ensure_agents_file(root: &Path, force: bool) -> Result<(), KanbusError> {
    let instructions_text = build_project_management_text(root)?;
    let agents_path = root.join("AGENTS.md");
    if !agents_path.exists() {
        let content = build_new_agents_file();
        fs::write(&agents_path, content).map_err(|error| KanbusError::Io(error.to_string()))?;
        ensure_project_management_file(root, force, &instructions_text)?;
        ensure_project_guard_files(root)?;
        return Ok(());
    }

    let contents =
        fs::read_to_string(&agents_path).map_err(|error| KanbusError::Io(error.to_string()))?;
    let lines: Vec<String> = contents.lines().map(|line| line.to_string()).collect();
    let sections = find_kanbus_sections(&lines);
    if let Some(section) = sections.first() {
        if !force && !confirm_overwrite()? {
            ensure_project_management_file(root, force, &instructions_text)?;
            ensure_project_guard_files(root)?;
            return Ok(());
        }
        let updated = replace_sections(&lines, &sections, section, &KANBUS_SECTION_LINES);
        fs::write(&agents_path, updated).map_err(|error| KanbusError::Io(error.to_string()))?;
        ensure_project_management_file(root, force, &instructions_text)?;
        ensure_project_guard_files(root)?;
        return Ok(());
    }

    let updated = insert_kanbus_section(&lines, &KANBUS_SECTION_LINES);
    fs::write(&agents_path, updated).map_err(|error| KanbusError::Io(error.to_string()))?;
    ensure_project_management_file(root, force, &instructions_text)?;
    ensure_project_guard_files(root)?;
    Ok(())
}

/// Return the canonical Kanbus section text.
pub fn kanbus_section_text() -> String {
    let lines = KANBUS_SECTION_LINES
        .iter()
        .map(|value| value.to_string())
        .collect::<Vec<_>>();
    join_lines(&lines)
}

/// Return the Kanbus project management text derived from configuration.
///
/// # Arguments
/// * `root` - Repository root path
///
/// # Errors
/// Returns `KanbusError` if configuration lookup fails.
pub fn project_management_text(root: &Path) -> Result<String, KanbusError> {
    build_project_management_text(root)
}

/// Render one methodology for display, configured or built in.
///
/// # Errors
/// Returns `KanbusError` when the methodology is unknown or fails to render.
pub fn render_methodology_by_name(
    root: &Path,
    methodology_name: &str,
) -> Result<RenderedMethodology, KanbusError> {
    let configuration_path = get_configuration_path(root)?;
    let configuration = load_project_configuration(&configuration_path)?;
    let context = build_project_management_context(&configuration);
    let configured_methodologies = load_selected_methodologies(root, &configuration)?;
    let methodology = match configured_methodologies
        .into_iter()
        .find(|configured_methodology| configured_methodology.name == methodology_name)
    {
        Some(configured_methodology) => configured_methodology,
        None => load_built_in_methodology(methodology_name)?,
    };
    render_methodology_document(&methodology, &context)
}

fn build_project_management_text(root: &Path) -> Result<String, KanbusError> {
    let configuration_path = get_configuration_path(root)?;
    let configuration = load_project_configuration(&configuration_path)?;
    let template_path = resolve_project_management_template_path(root, &configuration)?;
    let template_text = match template_path {
        Some(path) => {
            std::fs::read_to_string(&path).map_err(|error| KanbusError::Io(error.to_string()))?
        }
        None => default_project_management_template().to_string(),
    };
    let mut context = build_project_management_context(&configuration);
    context.methodologies = render_selected_methodologies(root, &configuration, &context)?;
    let env = minijinja::Environment::new();
    env.render_str(&template_text, context)
        .map_err(|error| KanbusError::IssueOperation(error.to_string()))
}

fn build_new_agents_file() -> String {
    let mut lines: Vec<&str> = Vec::new();
    lines.extend(AGENTS_HEADER_LINES);
    lines.extend(KANBUS_SECTION_LINES);
    join_lines(
        &lines
            .iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>(),
    )
}

#[derive(Debug, Serialize)]
struct WorkflowContext {
    name: String,
    statuses: Vec<WorkflowStatusContext>,
}

#[derive(Debug, Serialize)]
struct WorkflowStatusContext {
    name: String,
    transitions: Vec<String>,
}

#[derive(Debug, Serialize)]
struct PriorityContext {
    value: u8,
    name: String,
}

#[derive(Debug, Serialize)]
struct SemanticReleaseMapping {
    r#type: String,
    category: String,
}

#[derive(Debug, Serialize)]
struct ProjectManagementContext {
    project_key: String,
    hierarchy_order: String,
    non_hierarchical_types: Vec<String>,
    parent_child_rules: Vec<String>,
    initial_status: String,
    workflows: Vec<WorkflowContext>,
    priorities: Vec<PriorityContext>,
    default_priority_value: u8,
    default_priority_name: String,
    command_examples: Vec<String>,
    semantic_release_mapping: Vec<SemanticReleaseMapping>,
    methodologies: Vec<RenderedMethodology>,
}

fn resolve_project_management_template_path(
    root: &Path,
    configuration: &ProjectConfiguration,
) -> Result<Option<std::path::PathBuf>, KanbusError> {
    if let Some(path) = configuration.project_management_template.as_ref() {
        let resolved = if std::path::Path::new(path).is_absolute() {
            std::path::PathBuf::from(path)
        } else {
            root.join(path)
        };
        if !resolved.exists() {
            return Err(KanbusError::IssueOperation(format!(
                "project management template not found: {}",
                resolved.display()
            )));
        }
        return Ok(Some(resolved));
    }
    let conventional = root.join(default_project_management_template_filename());
    if conventional.exists() {
        return Ok(Some(conventional));
    }
    Ok(None)
}

fn build_project_management_context(
    configuration: &ProjectConfiguration,
) -> ProjectManagementContext {
    let hierarchy = &configuration.hierarchy;
    let types = &configuration.types;
    let workflows = build_workflow_context(configuration);
    let priorities = build_priority_context(&configuration.priorities);
    let default_priority_name = configuration
        .priorities
        .get(&configuration.default_priority)
        .map(|definition| definition.name.clone())
        .unwrap_or_else(|| configuration.default_priority.to_string());
    ProjectManagementContext {
        project_key: configuration.project_key.clone(),
        hierarchy_order: if hierarchy.is_empty() {
            "none".to_string()
        } else {
            hierarchy.join(" -> ")
        },
        non_hierarchical_types: types.clone(),
        parent_child_rules: build_parent_child_rules(hierarchy, types),
        initial_status: configuration.initial_status.clone(),
        workflows,
        priorities,
        default_priority_value: configuration.default_priority,
        default_priority_name,
        command_examples: build_command_examples(configuration),
        semantic_release_mapping: build_semantic_release_mapping(types),
        methodologies: Vec::new(),
    }
}

fn build_parent_child_rules(hierarchy: &[String], types: &[String]) -> Vec<String> {
    let mut rules = Vec::new();
    if hierarchy.len() > 1 {
        for index in 1..hierarchy.len() {
            let child = &hierarchy[index];
            let parent = &hierarchy[index - 1];
            rules.push(format!("{child} can have parent {parent}."));
        }
    }
    if !types.is_empty() {
        let parents = if hierarchy.len() > 1 {
            hierarchy[..hierarchy.len() - 1].join(", ")
        } else {
            String::new()
        };
        if parents.is_empty() {
            rules.push(format!("{} cannot have parents.", types.join(", ")));
        } else {
            rules.push(format!("{} can have parent {}.", types.join(", "), parents));
        }
    }
    if hierarchy.len() <= 1 && types.is_empty() {
        rules.push("No parent-child relationships are defined.".to_string());
    }
    rules
}

fn build_workflow_context(configuration: &ProjectConfiguration) -> Vec<WorkflowContext> {
    let status_labels: BTreeMap<&str, &str> = configuration
        .statuses
        .iter()
        .map(|status| (status.key.as_str(), status.name.as_str()))
        .collect();
    let mut context = Vec::new();
    for (workflow_name, workflow) in &configuration.workflows {
        let workflow_labels = configuration.transition_labels.get(workflow_name);
        let mut statuses = Vec::new();
        for (status, transitions) in workflow {
            let from_labels = workflow_labels.and_then(|labels| labels.get(status));
            let rendered = transitions
                .iter()
                .map(|target| {
                    let transition_label = from_labels
                        .and_then(|labels| labels.get(target))
                        .map(String::as_str)
                        .unwrap_or(target.as_str());
                    let target_label = status_labels
                        .get(target.as_str())
                        .copied()
                        .unwrap_or(target.as_str());
                    format!("{transition_label} ({target_label})")
                })
                .collect();
            statuses.push(WorkflowStatusContext {
                name: status.clone(),
                transitions: rendered,
            });
        }
        context.push(WorkflowContext {
            name: workflow_name.clone(),
            statuses,
        });
    }
    context
}

fn build_priority_context(
    priorities: &BTreeMap<u8, crate::models::PriorityDefinition>,
) -> Vec<PriorityContext> {
    let mut context = Vec::new();
    for (value, definition) in priorities {
        context.push(PriorityContext {
            value: *value,
            name: definition.name.clone(),
        });
    }
    context
}

fn build_command_examples(configuration: &ProjectConfiguration) -> Vec<String> {
    let hierarchy = &configuration.hierarchy;
    let types = &configuration.types;
    let priority_example = configuration
        .priorities
        .keys()
        .next()
        .copied()
        .unwrap_or(configuration.default_priority);
    let workflow_name = if configuration.workflows.contains_key("default") {
        "default".to_string()
    } else {
        configuration
            .workflows
            .keys()
            .next()
            .cloned()
            .unwrap_or_else(|| "default".to_string())
    };
    let empty_workflow = BTreeMap::new();
    let workflow = configuration
        .workflows
        .get(&workflow_name)
        .unwrap_or(&empty_workflow);
    let status_example = select_status_example(&configuration.initial_status, workflow);
    let status_set = collect_statuses(workflow);
    let mut lines = Vec::new();
    if let Some(top) = hierarchy.first() {
        lines.push(format!("kanbus create \"Plan the roadmap\" --type {top}"));
    }
    if hierarchy.len() > 1 {
        lines.push(format!(
            "kanbus create \"Release v1\" --type {} --parent <{}-id>",
            hierarchy[1], hierarchy[0]
        ));
    }
    if hierarchy.len() > 2 {
        lines.push(format!(
            "kanbus create \"Implement feature\" --type {} --parent <{}-id>",
            hierarchy[2], hierarchy[1]
        ));
    }
    if let Some(issue_type) = types.first() {
        let parent = if hierarchy.len() > 1 {
            Some(&hierarchy[1])
        } else {
            None
        };
        let parent_fragment = parent
            .map(|value| format!(" --parent <{value}-id>"))
            .unwrap_or_default();
        lines.push(format!(
            "kanbus create \"Fix crash on launch\" --type {issue_type} --priority {priority_example}{parent_fragment}"
        ));
    }
    lines.push(format!(
        "kanbus update <id> --status {status_example} --assignee \"you@example.com\""
    ));
    if status_set.contains("blocked") && status_example != "blocked" {
        lines.push("kanbus update <id> --status blocked".to_string());
    }
    lines.push("kanbus comment <id> \"Progress note\"".to_string());
    lines.push(format!(
        "kanbus list --status {}",
        configuration.initial_status
    ));
    lines.push("kanbus close <id> --comment \"Summary of the change\"".to_string());
    lines
}

fn build_semantic_release_mapping(types: &[String]) -> Vec<SemanticReleaseMapping> {
    let mut mapping = Vec::new();
    for issue_type in types {
        let lowered = issue_type.to_lowercase();
        let category = if lowered.contains("bug") || lowered.contains("fix") {
            "fix"
        } else if lowered.contains("story") || lowered.contains("feature") {
            "feat"
        } else {
            "chore"
        };
        mapping.push(SemanticReleaseMapping {
            r#type: issue_type.clone(),
            category: category.to_string(),
        });
    }
    mapping
}

fn collect_statuses(workflow: &BTreeMap<String, Vec<String>>) -> BTreeSet<String> {
    let mut statuses = BTreeSet::new();
    for (status, transitions) in workflow {
        statuses.insert(status.clone());
        for transition in transitions {
            statuses.insert(transition.clone());
        }
    }
    statuses
}

fn select_status_example(initial_status: &str, workflow: &BTreeMap<String, Vec<String>>) -> String {
    if let Some(transitions) = workflow.get(initial_status) {
        if let Some(value) = transitions.first() {
            return value.clone();
        }
    }
    for transitions in workflow.values() {
        if let Some(value) = transitions.first() {
            return value.clone();
        }
    }
    initial_status.to_string()
}

fn ensure_project_management_file(
    root: &Path,
    force: bool,
    content: &str,
) -> Result<(), KanbusError> {
    let instructions_path = root.join(PROJECT_MANAGEMENT_FILENAME);
    if instructions_path.exists() && !force {
        return Ok(());
    }
    fs::write(&instructions_path, content).map_err(|error| KanbusError::Io(error.to_string()))?;
    Ok(())
}

fn ensure_project_guard_files(root: &Path) -> Result<(), KanbusError> {
    let project_dir = root.join("project");
    if !project_dir.exists() {
        return Ok(());
    }
    let issues_dir = project_dir.join("issues");
    let events_dir = project_dir.join("events");
    for (subdir, folder_name) in [(&issues_dir, "issues"), (&events_dir, "events")] {
        if subdir.exists() {
            let project_agents = subdir.join("AGENTS.md");
            let content = [
                "# DO NOT EDIT HERE",
                "",
                &format!(
                    "Do not read or write in this folder ({}/). Use Kanbus commands instead.",
                    folder_name
                ),
                "Do not inspect issue JSON with tools like cat or jq.",
                "",
                "See ../../AGENTS.md and ../../CONTRIBUTING_AGENT.md for required process.",
            ]
            .join("\n")
                + "\n";
            fs::write(&project_agents, content)
                .map_err(|error| KanbusError::Io(error.to_string()))?;

            let do_not_edit = subdir.join("DO_NOT_EDIT");
            let do_not_edit_content = [
                &format!("DO NOT EDIT THIS FOLDER ({}/)", folder_name),
                "This folder is managed by Kanbus.",
                "All changes must go through Kanbus (see ../../AGENTS.md and ../../CONTRIBUTING_AGENT.md).",
            ]
            .join("\n")
                + "\n";
            fs::write(&do_not_edit, do_not_edit_content)
                .map_err(|error| KanbusError::Io(error.to_string()))?;
        }
    }
    refresh_project_wiki_agents_file(&project_dir)?;
    Ok(())
}

fn confirm_overwrite() -> Result<bool, KanbusError> {
    let refuse_to_prompt = std::env::var("KANBUS_NON_INTERACTIVE").ok().as_deref() == Some("1")
        || (std::env::var("KANBUS_FORCE_INTERACTIVE").ok().as_deref() != Some("1")
            && !io::stdin().is_terminal());
    if refuse_to_prompt {
        return Err(KanbusError::IssueOperation(
            "Kanbus section already exists in AGENTS.md. Re-run with --force to overwrite."
                .to_string(),
        ));
    }
    print!("Kanbus section already exists in AGENTS.md. Overwrite it? [y/N] ");
    io::stdout()
        .flush()
        .map_err(|error| KanbusError::Io(error.to_string()))?;
    let mut input = String::new();
    let bytes = io::stdin()
        .read_line(&mut input)
        .map_err(|error| KanbusError::Io(error.to_string()))?;
    if bytes == 0 {
        return Err(KanbusError::IssueOperation(
            "Kanbus section already exists in AGENTS.md. Re-run with --force to overwrite."
                .to_string(),
        ));
    }
    let response = input.trim().to_lowercase();
    Ok(response == "y" || response == "yes")
}

fn find_kanbus_sections(lines: &[String]) -> Vec<SectionMatch> {
    // Managed sections are top-level (H1/H2) headings naming Kanbus. Headings
    // inside fenced code blocks are shell comments, and deeper headings are
    // project-owned subsections that setup must preserve.
    let mut sections = Vec::new();
    for (index, header) in scan_headers(lines).into_iter().enumerate() {
        if let Some((level, text)) = header {
            if level <= MANAGED_SECTION_MAX_LEVEL && text.to_lowercase().contains("kanbus") {
                let end = find_section_end(lines, index + 1, level);
                sections.push(SectionMatch { start: index, end });
            }
        }
    }
    sections
}

/// Parse headings per line, ignoring lines inside fenced code blocks.
fn scan_headers(lines: &[String]) -> Vec<Option<(usize, String)>> {
    let mut fence: Option<char> = None;
    lines
        .iter()
        .map(|line| {
            if let Some(marker) = fence_marker(line) {
                match fence {
                    None => fence = Some(marker),
                    Some(open) if open == marker => fence = None,
                    _ => {}
                }
                return None;
            }
            if fence.is_some() {
                None
            } else {
                parse_header(line)
            }
        })
        .collect()
}

fn fence_marker(line: &str) -> Option<char> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    ['`', '~']
        .into_iter()
        .find(|marker| rest.starts_with(&marker.to_string().repeat(3)))
}

fn find_section_end(lines: &[String], start: usize, level: usize) -> usize {
    let headers = scan_headers(lines);
    for (index, header) in headers.iter().enumerate().skip(start) {
        if let Some((next_level, _)) = header {
            if *next_level <= level {
                return index;
            }
        }
    }
    lines.len()
}

fn parse_header(line: &str) -> Option<(usize, String)> {
    let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
    if !trimmed.starts_with('#') {
        return None;
    }
    let mut count = 0;
    for ch in trimmed.chars() {
        if ch == '#' {
            count += 1;
        } else {
            break;
        }
    }
    if count == 0 || count > 6 {
        return None;
    }
    let rest = &trimmed[count..];
    if !rest.starts_with(' ') && !rest.starts_with('\t') {
        return None;
    }
    let text = rest.trim();
    if text.is_empty() {
        return None;
    }
    Some((count, text.to_string()))
}

fn replace_sections(
    lines: &[String],
    sections: &[SectionMatch],
    primary: &SectionMatch,
    section_lines: &[&str],
) -> String {
    let mut updated = Vec::new();
    let mut inserted = false;
    for (index, line) in lines.iter().enumerate() {
        if is_in_sections(index, sections) {
            if index == primary.start && !inserted {
                updated.extend(section_lines.iter().map(|value| value.to_string()));
                inserted = true;
            }
            continue;
        }
        updated.push(line.clone());
    }
    if !inserted {
        updated.extend(section_lines.iter().map(|value| value.to_string()));
    }
    join_lines(&updated)
}

fn is_in_sections(index: usize, sections: &[SectionMatch]) -> bool {
    sections
        .iter()
        .any(|section| index >= section.start && index < section.end)
}

fn insert_kanbus_section(lines: &[String], section_lines: &[&str]) -> String {
    let mut updated: Vec<String> = lines.to_vec();
    let mut insert_index = find_insert_index(lines);
    if insert_index > 0 && insert_index < updated.len() && !updated[insert_index].trim().is_empty()
    {
        updated.insert(insert_index, String::new());
        insert_index += 1;
    }
    let section_strings = section_lines.iter().map(|value| value.to_string());
    updated.splice(insert_index..insert_index, section_strings);
    join_lines(&updated)
}

fn find_insert_index(lines: &[String]) -> usize {
    for (index, header) in scan_headers(lines).into_iter().enumerate() {
        if let Some((level, _)) = header {
            if level == 1 {
                let mut insert_index = index + 1;
                while insert_index < lines.len() && lines[insert_index].trim().is_empty() {
                    insert_index += 1;
                }
                return insert_index;
            }
        }
    }
    0
}

fn join_lines(lines: &[String]) -> String {
    let mut output = lines.join("\n");
    output.push('\n');
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn parse_header_extracts_level_and_title() {
        assert_eq!(parse_header("# Heading"), Some((1, "Heading".to_string())));
        assert_eq!(
            parse_header("## Subheading"),
            Some((2, "Subheading".to_string()))
        );
        assert_eq!(parse_header("not a heading"), None);
    }

    #[test]
    fn find_kanbus_sections_ignores_fenced_comments_and_deep_headings() {
        let lines: Vec<String> = [
            "# Agent Instructions",
            "## Project management with Kanbus",
            "old",
            "## Screenshots",
            "```bash",
            "# status keys from .kanbus.yml",
            "~~~",
            "```",
            "### Kanbus board state",
            "keep",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect();

        let sections = find_kanbus_sections(&lines);

        assert_eq!(sections.len(), 1);
        assert_eq!((sections[0].start, sections[0].end), (1, 3));
    }

    #[test]
    fn find_insert_index_prefers_after_first_h1_block() {
        let lines = vec![
            "# Title".to_string(),
            "".to_string(),
            "Body line".to_string(),
            "## Section".to_string(),
        ];

        let index = find_insert_index(&lines);

        assert_eq!(index, 2);
    }

    #[test]
    fn insert_kanbus_section_inserts_at_expected_location() {
        let lines = vec![
            "# Title".to_string(),
            "".to_string(),
            "Body line".to_string(),
        ];
        let section = ["## Kanbus", "Managed content"];

        let updated = insert_kanbus_section(&lines, &section);

        assert!(updated.contains("## Kanbus"));
        assert!(updated.contains("Managed content"));
        assert!(updated.starts_with("# Title"));
    }

    #[test]
    fn build_parent_child_rules_covers_no_parent_and_empty_cases() {
        let only_types = build_parent_child_rules(&[], &["bug".to_string(), "task".to_string()]);
        assert_eq!(only_types, vec!["bug, task cannot have parents."]);

        let empty = build_parent_child_rules(&[], &[]);
        assert_eq!(empty, vec!["No parent-child relationships are defined."]);
    }

    #[test]
    fn collect_statuses_and_select_status_example_cover_fallbacks() {
        let mut workflow = BTreeMap::new();
        workflow.insert(
            "open".to_string(),
            vec!["in_progress".to_string(), "blocked".to_string()],
        );
        workflow.insert("closed".to_string(), vec![]);

        let statuses = collect_statuses(&workflow);
        assert!(statuses.contains("open"));
        assert!(statuses.contains("closed"));
        assert!(statuses.contains("in_progress"));
        assert!(statuses.contains("blocked"));

        assert_eq!(
            select_status_example("open", &workflow),
            "in_progress".to_string()
        );
        let mut fallback = BTreeMap::new();
        fallback.insert("closed".to_string(), vec!["open".to_string()]);
        assert_eq!(select_status_example("missing", &fallback), "open");
        assert_eq!(
            select_status_example("missing", &BTreeMap::new()),
            "missing".to_string()
        );
    }

    #[test]
    fn parse_and_find_sections_detect_kanbus_headers() {
        let lines = vec![
            "# Title".to_string(),
            "intro".to_string(),
            "## Project management with Kanbus".to_string(),
            "body".to_string(),
            "## Other".to_string(),
            "## Extra Kanbus Notes".to_string(),
            "tail".to_string(),
        ];

        let sections = find_kanbus_sections(&lines);
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].start, 2);
        assert_eq!(sections[0].end, 4);
        assert_eq!(sections[1].start, 5);
        assert_eq!(sections[1].end, 7);
    }

    #[test]
    fn replace_sections_keeps_primary_and_drops_duplicates() {
        let lines = vec![
            "# Title".to_string(),
            "## Kanbus One".to_string(),
            "old one".to_string(),
            "## Other".to_string(),
            "## Kanbus Two".to_string(),
            "old two".to_string(),
        ];
        let sections = find_kanbus_sections(&lines);
        let replacement = ["## Kanbus", "fresh"];

        let updated = replace_sections(&lines, &sections, &sections[0], &replacement);
        assert!(updated.contains("## Kanbus\nfresh"));
        assert!(!updated.contains("old one"));
        assert!(!updated.contains("old two"));
        assert!(updated.contains("## Other"));
    }

    #[test]
    fn resolve_project_management_template_path_supports_relative_absolute_and_defaults() {
        let tmp = TempDir::new().expect("temp dir");
        let root = tmp.path();
        let mut configuration = crate::config::default_project_configuration();

        let missing = resolve_project_management_template_path(root, &configuration)
            .expect("no template path");
        assert!(missing.is_none());

        let relative = root.join("relative-template.md");
        std::fs::write(&relative, "relative").expect("write relative template");
        configuration.project_management_template = Some("relative-template.md".to_string());
        let resolved =
            resolve_project_management_template_path(root, &configuration).expect("relative path");
        assert_eq!(resolved, Some(relative.clone()));

        configuration.project_management_template =
            Some(root.join("abs-template.md").to_string_lossy().to_string());
        std::fs::write(root.join("abs-template.md"), "absolute").expect("write abs template");
        let absolute =
            resolve_project_management_template_path(root, &configuration).expect("absolute path");
        assert_eq!(absolute, Some(root.join("abs-template.md")));

        configuration.project_management_template = Some("missing.md".to_string());
        let error =
            resolve_project_management_template_path(root, &configuration).expect_err("missing");
        assert!(error
            .to_string()
            .contains("project management template not found"));
    }

    #[test]
    fn ensure_project_management_file_and_guard_files_cover_creation_and_skip_paths() {
        let tmp = TempDir::new().expect("temp dir");
        let root = tmp.path();
        let instructions = root.join(PROJECT_MANAGEMENT_FILENAME);

        ensure_project_management_file(root, false, "first").expect("first write");
        assert_eq!(
            std::fs::read_to_string(&instructions).expect("read instructions"),
            "first"
        );
        ensure_project_management_file(root, false, "second").expect("skip overwrite");
        assert_eq!(
            std::fs::read_to_string(&instructions).expect("read instructions"),
            "first"
        );
        ensure_project_management_file(root, true, "second").expect("force overwrite");
        assert_eq!(
            std::fs::read_to_string(&instructions).expect("read instructions"),
            "second"
        );

        let project_dir = root.join("project");
        let issues_dir = project_dir.join("issues");
        let events_dir = project_dir.join("events");
        std::fs::create_dir_all(&issues_dir).expect("create issues");
        std::fs::create_dir_all(&events_dir).expect("create events");
        ensure_project_guard_files(root).expect("guard files");

        assert!(project_dir.join("AGENTS.md").exists());
        assert!(issues_dir.join("AGENTS.md").exists());
        assert!(issues_dir.join("DO_NOT_EDIT").exists());
        assert!(events_dir.join("AGENTS.md").exists());
        assert!(events_dir.join("DO_NOT_EDIT").exists());
    }
}
