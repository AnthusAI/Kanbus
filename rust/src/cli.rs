//! CLI command definitions.

use std::env;
use std::ffi::OsString;
use std::io::IsTerminal;
use std::io::Write;
use std::path::Path;

use chrono::Utc;
use clap::error::ErrorKind;
use clap::{Parser, Subcommand};
use std::collections::HashSet;

use crate::agent_metadata::{
    emit_agent_provenance_warning, format_agent_display_line, reject_agent_metadata_in_beads_mode,
    resolve_agent_metadata, terminal_is_interactive, AgentMetadataRequest,
};
use crate::agents_management::ensure_agents_file;
use crate::beads_write::{
    add_beads_comment, add_beads_dependency, create_beads_issue, delete_beads_comment,
    delete_beads_issue, remove_beads_dependency, update_beads_comment, update_beads_issue,
};
use crate::board_sync::{
    configure_merge_driver, format_resolve_report, resolve_conflicted_issue_files,
    run_merge_driver, sync_board, SyncOptions,
};
use crate::cloud_tokens::{create_cloud_token, list_cloud_tokens, revoke_cloud_token};
use crate::config_loader::{load_project_configuration, load_repository_environment};
use crate::console_screenshot::capture_console_screenshot;
use crate::console_snapshot::build_console_snapshot;
use crate::console_telemetry::stream_console_telemetry;
use crate::content_validation::validate_code_blocks;
use crate::coordination::{run_coordination, CoordinationOperation};
use crate::daemon_client::{request_shutdown, request_status};
use crate::daemon_server::run_daemon;
use crate::dependencies::{add_dependency, list_ready_issues, remove_dependency};
use crate::dependency_tree::{build_dependency_tree, render_dependency_tree};
use crate::doctor::run_doctor;
use crate::error::KanbusError;
use crate::file_io::{
    canonicalize_path, detect_repairable_project_issues,
    detect_repairable_project_issues_with_context, ensure_git_repository, get_configuration_path,
    initialize_project, repair_project_structure, resolve_root,
};
use crate::github_security_sync::{pull_dependabot_from_github, pull_dependabot_from_github_beads};
use crate::hooks::{
    list_hooks, run_lifecycle_hooks_with_context, serialize_issue, validate_hooks, HookEvent,
    HookExecutionOptions, HookPhase,
};
use crate::ids::format_issue_key;
use crate::issue_close::close_issue;
use crate::issue_comment::{add_comment, delete_comment, ensure_issue_comment_ids, update_comment};
use crate::issue_commit::commit_project_issues;
use crate::issue_creation::{create_issue_with_context, IssueCreationRequest};
use crate::issue_delete::delete_issue;
use crate::issue_display::format_issue_for_display;
use crate::issue_line::{compute_widths, format_empty_status_lines, format_issue_line};
use crate::issue_listing::{list_issues, list_issues_with_context};
use crate::issue_lookup::{load_issue_from_project, load_issue_from_project_with_context};
use crate::issue_transfer::{localize_issue, promote_issue};
use crate::issue_update::{update_issue, update_issue_with_context};
use crate::jira_sync::pull_from_jira;
use crate::kanbus_version::enforce_kanbus_version;
use crate::maintenance::{collect_project_stats, validate_project};
use crate::migration::{
    load_beads_issue_by_id, load_beads_issue_from_workspace, load_beads_issues, migrate_from_beads,
    migrate_from_beads_into_project,
};
use crate::models::IssueData;
use crate::project_context::{locate_configuration_path, ProjectContext};
use crate::queries::{filter_issues, search_issues};
use crate::rich_text_signals::{
    apply_text_quality_signals, emit_signals, start_stderr_capture, take_captured_stderr,
};
use crate::right_now_command::{
    resolve_right_now_output_format, run_right_now_command, RightNowCommandOptions,
};
use crate::snyk_sync::pull_from_snyk;
use crate::standup_command::{run_standup_command, StandupCommandOptions};
use crate::summarize::get_comment_display_text;
use crate::text_editor::{edit_create, edit_insert, edit_str_replace, edit_view};
use crate::users::get_current_user;
const DEP_USAGE: &str = "usage: kanbus dep <identifier> blocked-by|relates-to <target>\n       kanbus dep <identifier> remove blocked-by|relates-to <target>\n       kanbus dep tree <identifier> [--depth N] [--format FORMAT]";

use crate::wiki::{
    apply_wiki_page_limit, check_wiki_page_links, format_wiki_link_problem, format_wiki_list_json,
    format_wiki_render_json, format_wiki_search_json, init_wiki, lint_wiki, list_wiki_pages,
    render_wiki_page, resolve_wiki_page_path, search_wiki_pages, show_wiki_page, WikiRenderRequest,
};
use crate::wiki_markus::convert_wiki_markdown_to_html;

/// Kanbus CLI arguments.
#[derive(Debug, Parser)]
#[command(
    name = "kbs",
    version = env!("GIT_VERSION"),
    after_help = "Examples:
  kbs list                                     list all issues
  kbs list --limit 10                          cap output to 10 issues
  kbs issues                                   alias for: kbs list
  kbs epics / kbs tasks / kbs bugs             list by type
  kbs create \"Fix login bug\" --type bug        create an issue
  kbs create \"Release v1\" --type epic --parent <id>
  kbs show <id>                                show issue details
  kbs update <id> --status in_progress         update status
  kbs move <id> epic                           change issue type
  kbs comment <id> \"Progress note\"             add a comment
  kbs close <id> --comment \"Summary\"            close an issue with a comment

Issue types:  initiative > epic > story / task / bug > sub-task
Statuses:     backlog  open  in_progress  blocked  closed
Priorities:   0=critical  1=high  2=medium(default)  3=low  4=trivial"
)]
pub struct Cli {
    /// Enable Beads compatibility mode (read .beads/issues.jsonl).
    #[arg(long)]
    beads: bool,
    /// Disable policy guidance hooks for this command.
    #[arg(long = "no-guidance")]
    no_guidance: bool,
    /// Disable all lifecycle hooks for this command.
    #[arg(long = "no-hooks")]
    no_hooks: bool,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum LifecycleCommands {
    /// Batch compact (summarize) issues based on lifecycle policies
    Compact {
        #[arg(long, help = "Process all eligible issues")]
        all: bool,
        #[arg(long, help = "Filter issues by query")]
        query: Option<String>,
        #[arg(long, help = "Show which issues would be compacted without mutating")]
        dry_run: bool,
        #[arg(long, help = "Only compact archived issues (closed > 30 days)")]
        archived_only: bool,
        #[arg(long, help = "Limit number of issues to compact")]
        max_items: Option<usize>,
    },
}

#[derive(Debug, Subcommand)]
enum CoordinationCommands {
    /// Record a Git-backed soft claim for a resource.
    Claim {
        /// Resource key to claim.
        #[arg(long)]
        resource: String,
        /// Claim owner identifier.
        #[arg(long)]
        owner: String,
        /// Stable claim identifier.
        #[arg(long = "claim-id")]
        claim_id: String,
        /// Positive logical revision supplied by the router.
        #[arg(long, default_value_t = 1)]
        revision: u64,
    },
    /// Renew the selected owner's soft lease.
    Renew {
        /// Resource key to renew.
        #[arg(long)]
        resource: String,
        /// Claim owner identifier.
        #[arg(long)]
        owner: String,
        /// Stable claim identifier.
        #[arg(long = "claim-id")]
        claim_id: String,
        /// Replacement TTL (positive integer followed by s, m, or h).
        #[arg(long)]
        extend: Option<String>,
    },
    /// Release the selected owner's soft lease.
    Release {
        /// Resource key to release.
        #[arg(long)]
        resource: String,
        /// Claim owner identifier.
        #[arg(long)]
        owner: String,
        /// Stable claim identifier.
        #[arg(long = "claim-id")]
        claim_id: String,
    },
    /// Inspect current soft ownership for a resource.
    Inspect {
        /// Resource key to inspect.
        #[arg(long)]
        resource: String,
    },
    /// Publish an artifact reference for a logical task revision.
    PublishResult {
        /// Resource key for the logical task.
        #[arg(long)]
        resource: String,
        /// Positive logical revision to publish.
        #[arg(long)]
        revision: u64,
        /// Artifact reference produced by the worker.
        #[arg(long)]
        artifact: String,
    },
}

#[derive(Debug, Subcommand)]
enum RouterCommands {
    /// Show the deterministic router plan.
    Plan {
        /// Emit the versioned JSON plan.
        #[arg(long)]
        json: bool,
    },
    /// Run the router once or keep reconciling in watch mode.
    Run {
        /// Process at most the first eligible package.
        #[arg(long, conflicts_with = "watch")]
        once: bool,
        /// Reconcile packages and forge events until stopped.
        #[arg(long, conflicts_with = "once")]
        watch: bool,
    },
    /// Show scheduler state and held routes.
    Status,
    /// Stop a watch-mode scheduler after its current package run.
    Stop,
    /// Pause new issue-router scheduling.
    Pause,
    /// Resume issue-router scheduling.
    Resume,
    /// Hold a class or provider profile from new scheduling.
    Hold {
        /// Class route to hold.
        #[arg(long, group = "held_route")]
        class: Option<String>,
        /// Pinned provider profile to hold.
        #[arg(long = "provider-profile", group = "held_route")]
        provider_profile: Option<String>,
    },
    /// Release a held class or provider profile.
    Unhold {
        /// Class route to release.
        #[arg(long, group = "held_route")]
        class: Option<String>,
        /// Pinned provider profile to release.
        #[arg(long = "provider-profile", group = "held_route")]
        provider_profile: Option<String>,
    },
    /// Cancel an active package while preserving its last accepted checkpoint.
    Cancel {
        /// Package root issue identifier.
        issue_id: String,
    },
    /// Surface a preserved agent session, branch, and transcript metadata.
    Recover {
        /// Package root issue identifier.
        issue_id: String,
    },
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Coordinate distributed workers using Git-backed soft leases.
    Coordination {
        #[command(subcommand)]
        command: CoordinationCommands,
    },
    /// Deterministically dispatch routed issue packages to a coding agent (Codex or OpenCode).
    Router {
        #[command(subcommand)]
        command: RouterCommands,
    },
    /// Issue lifecycle management commands
    Lifecycle {
        #[command(subcommand)]
        command: LifecycleCommands,
    },
    /// Initialize a Kanbus project in the current repository.
    Init {
        /// Create project-local alongside project.
        #[arg(long)]
        local: bool,
    },
    /// Set up Kanbus helper files.
    Setup {
        #[command(subcommand)]
        command: SetupCommands,
    },
    /// Work with the methodologies configured in .kanbus.yml.
    Methodology {
        #[command(subcommand)]
        command: MethodologyCommands,
    },
    /// Create a new issue.
    ///
    /// Issue types follow a hierarchy: initiative > epic > story / task / bug > sub-task.
    /// Use --parent to attach an issue to a parent.
    ///
    /// Examples:
    ///   kbs create "Plan the roadmap" --type initiative
    ///   kbs create "Release v1" --type epic --parent <initiative-id>
    ///   kbs create "Implement login" --type task --parent <epic-id>
    ///   kbs create "Fix crash on launch" --type bug --priority 0 --parent <epic-id>
    Create {
        /// Issue title.
        #[arg(num_args = 0.., value_name = "TITLE")]
        title: Vec<String>,
        /// Issue type override.
        #[arg(long = "type", value_name = "TYPE")]
        issue_type: Option<String>,
        /// Issue priority override.
        #[arg(long)]
        priority: Option<u8>,
        /// Issue assignee.
        #[arg(long)]
        assignee: Option<String>,
        /// Parent issue identifier.
        #[arg(long)]
        parent: Option<String>,
        /// Explicitly specify the issue ID.
        #[arg(long, value_name = "ID")]
        id: Option<String>,
        /// Issue labels.
        #[arg(long)]
        label: Vec<String>,
        /// Issue description.
        #[arg(long, num_args = 1..)]
        description: Option<Vec<String>>,
        /// Create the issue in project-local.
        #[arg(long)]
        local: bool,
        /// Project label to create the issue in: this project or a virtual project. Overrides new_issue_project.
        #[arg(long, value_name = "LABEL")]
        project: Option<String>,
        /// Bypass validation checks.
        #[arg(long = "no-validate")]
        no_validate: bool,
        /// Deprecated: UI control commands are being migrated to pub/sub.
        #[arg(long)]
        focus: bool,
        /// Agent platform identifier for provenance metadata.
        #[arg(long = "agent-platform")]
        agent_platform: Option<String>,
        /// Agent model identifier for provenance metadata.
        #[arg(long = "agent-model")]
        agent_model: Option<String>,
        /// Agent session or bot name for provenance metadata.
        #[arg(long = "agent-name")]
        agent_name: Option<String>,
        /// Agent settings JSON object for provenance metadata.
        #[arg(long = "agent-settings")]
        agent_settings: Option<String>,
        /// Do not warn when agent provenance is incomplete. See CONTRIBUTING_AGENT.md.
        #[arg(long = "no-agent-provenance")]
        no_agent_provenance: bool,
        /// Print machine-readable JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Show an issue.
    Show {
        /// Issue identifier.
        identifier: String,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
        /// Bypass summary interception and show full raw data.
        #[arg(long)]
        raw: bool,
        /// Project root to scope lookup (directory containing .kanbus.yml).
        #[arg(long = "project-root")]
        project_root: Option<std::path::PathBuf>,
    },
    /// Update an issue.
    Update {
        /// Issue identifier.
        identifier: String,
        /// Updated title.
        #[arg(long, num_args = 1..)]
        title: Option<Vec<String>>,
        /// Updated description.
        #[arg(long, num_args = 1..)]
        description: Option<Vec<String>>,
        /// Updated status.
        #[arg(long)]
        status: Option<String>,
        /// Updated priority.
        #[arg(long)]
        priority: Option<u8>,
        /// Updated assignee.
        #[arg(long)]
        assignee: Option<String>,
        /// Add label(s).
        #[arg(long = "add-label")]
        add_labels: Vec<String>,
        /// Remove label(s).
        #[arg(long = "remove-label")]
        remove_labels: Vec<String>,
        /// Set labels (comma-separated).
        #[arg(long = "set-labels")]
        set_labels: Option<String>,
        /// Updated parent issue identifier.
        #[arg(long)]
        parent: Option<String>,
        /// Claim the issue.
        #[arg(long)]
        claim: bool,
        /// Bypass validation checks.
        #[arg(long = "no-validate")]
        no_validate: bool,
        /// Agent platform identifier for provenance metadata.
        #[arg(long = "agent-platform")]
        agent_platform: Option<String>,
        /// Agent model identifier for provenance metadata.
        #[arg(long = "agent-model")]
        agent_model: Option<String>,
        /// Agent session or bot name for provenance metadata.
        #[arg(long = "agent-name")]
        agent_name: Option<String>,
        /// Agent settings JSON object for provenance metadata.
        #[arg(long = "agent-settings")]
        agent_settings: Option<String>,
        /// Print machine-readable JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Bulk issue operations.
    Bulk {
        #[command(subcommand)]
        command: BulkCommands,
    },
    /// Move an issue to a different issue type.
    Move {
        /// Issue identifier.
        identifier: String,
        /// Target issue type.
        issue_type: String,
        /// Optional status override while moving.
        #[arg(long)]
        status: Option<String>,
        /// Bypass validation checks.
        #[arg(long = "no-validate")]
        no_validate: bool,
    },
    /// Close an issue.
    Close {
        /// Issue identifier.
        identifier: String,
        /// Add a comment before closing.
        #[arg(long)]
        comment: Option<String>,
        /// Print machine-readable JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Commit board state (issues and events) to git.
    Commit,
    /// Merge the upstream board into this branch and push the result.
    Sync {
        /// Report what would merge without changing anything.
        #[arg(long)]
        dry_run: bool,
        /// Merge but do not push.
        #[arg(long)]
        no_push: bool,
    },
    /// Resolve conflicted issue files left by a git merge, rebase or pull.
    Resolve {
        /// Repository-relative issue paths to resolve; default is every conflicted issue file.
        paths: Vec<String>,
        /// Configure the optional git merge driver for this clone and exit.
        #[arg(long)]
        configure_driver: bool,
    },
    /// Git merge driver entry point: merge three versions of one issue file.
    #[command(hide = true)]
    MergeDriver {
        /// Common ancestor file.
        base: std::path::PathBuf,
        /// Current branch file, overwritten with the merge.
        ours: std::path::PathBuf,
        /// Other branch file.
        theirs: std::path::PathBuf,
    },
    /// Delete an issue.
    Delete {
        /// Issue identifier.
        identifier: String,
        /// Skip confirmation prompts.
        #[arg(long)]
        yes: bool,
        /// Also delete descendants after confirmation.
        #[arg(long)]
        recursive: bool,
    },
    /// Add a comment to an issue.
    Comment {
        #[command(subcommand)]
        command: Option<CommentCommands>,
        /// Issue identifier.
        identifier: Option<String>,
        /// Comment text.
        #[arg(required = false)]
        text: Vec<String>,
        /// Read comment body from file ('-' for stdin).
        #[arg(long = "body-file", value_name = "PATH")]
        body_file: Option<String>,
        /// Bypass validation checks.
        #[arg(long = "no-validate")]
        no_validate: bool,
        /// Agent platform identifier for provenance metadata.
        #[arg(long = "agent-platform")]
        agent_platform: Option<String>,
        /// Agent model identifier for provenance metadata.
        #[arg(long = "agent-model")]
        agent_model: Option<String>,
        /// Agent session or bot name for provenance metadata.
        #[arg(long = "agent-name")]
        agent_name: Option<String>,
        /// Agent settings JSON object for provenance metadata.
        #[arg(long = "agent-settings")]
        agent_settings: Option<String>,
        /// Do not warn when agent provenance is incomplete. See CONTRIBUTING_AGENT.md.
        #[arg(long = "no-agent-provenance")]
        no_agent_provenance: bool,
        /// Print machine-readable JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// List issues.
    ///
    /// Examples:
    ///   kbs list                                    all issues
    ///   kbs list --type epic                        only epics
    ///   kbs list --status open                      only open issues
    ///   kbs list --type task --status in_progress
    ///   kbs list --parent <id>                      children of an issue
    ///   kbs list --limit 10                         cap output to 10 issues
    ///   kbs list --all                              show all issues
    ///   kbs issues / kbs epics / kbs tasks / kbs bugs   shorthand aliases
    List {
        /// Status filter.
        #[arg(long)]
        status: Option<String>,
        /// Type filter.
        #[arg(long = "type")]
        issue_type: Option<String>,
        /// Assignee filter.
        #[arg(long)]
        assignee: Option<String>,
        /// Label filter.
        #[arg(long)]
        label: Option<String>,
        /// Parent identifier filter. Accepts full ids and unique prefixes.
        #[arg(long)]
        parent: Option<String>,
        /// Sort key.
        #[arg(long)]
        sort: Option<String>,
        /// Search term.
        #[arg(long)]
        search: Option<String>,
        /// Filter by project label.
        #[arg(long = "project")]
        project: Vec<String>,
        /// Exclude local issues.
        #[arg(long = "no-local")]
        no_local: bool,
        /// Show only local issues.
        #[arg(long = "local-only")]
        local_only: bool,
        /// Maximum issues to display (0 for no limit).
        #[arg(long)]
        limit: Option<usize>,
        /// Show all issues (same as --limit 0).
        #[arg(long)]
        all: bool,
        /// Plain, non-colorized output for machine parsing.
        #[arg(long)]
        porcelain: bool,
        /// Show full issue keys even in single-project context.
        #[arg(long = "full-ids")]
        full_ids: bool,
        /// Print machine-readable JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Validate project integrity.
    Validate {
        /// Print machine-readable JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Repair a broken project structure.
    Repair {
        /// Repair without prompting.
        #[arg(long)]
        yes: bool,
    },
    /// Rename a project key and all issue IDs.
    Rekey {
        /// New project key.
        new_key: String,
        /// Print planned changes without modifying files.
        #[arg(long)]
        dry_run: bool,
    },
    /// Promote a local issue to shared.
    Promote {
        /// Issue identifier.
        identifier: String,
    },
    /// Move a shared issue to project-local.
    Localize {
        /// Issue identifier.
        identifier: String,
    },
    /// Report project statistics.
    Stats,
    /// Manage issue dependencies.
    #[command(
        name = "dep",
        trailing_var_arg = true,
        allow_hyphen_values = true,
        about = "Manage issue dependencies",
        long_about = "Manage issue dependencies\n\nExamples:\n  kanbus dep kanbus-child blocked-by kanbus-parent\n  kanbus dep kanbus-left relates-to kanbus-right\n  kanbus dep kanbus-left remove blocked-by kanbus-right\n  kanbus dep tree kanbus-child"
    )]
    Dep {
        /// Raw arguments: <id> blocked-by|relates-to <target> | <id> remove <type> <target> | tree <id> [--depth N] [--format FORMAT]
        #[arg(num_args = 0..)]
        args: Vec<String>,
    },
    /// List issues that are ready (not blocked).
    Ready {
        /// Exclude local issues.
        #[arg(long = "no-local")]
        no_local: bool,
        /// Show only local issues.
        #[arg(long = "local-only")]
        local_only: bool,
    },
    /// List recently-updated issues with right-now summaries.
    #[command(
        name = "now",
        after_help = "Examples:\n  \
kbs now                          YAML tree of recently-updated issues (cap 30)\n  \
kbs now --list                   reverse-chronological YAML list\n  \
kbs now --all                    every issue as a YAML tree\n  \
kbs now --limit 10               10 most recently updated\n  \
kbs now kbs-abc                  issue and descendants as a YAML tree\n  \
kbs now kbs-abc --no-recursive   that issue only\n  \
kbs now kbs-abc --list           descendants as a flat YAML list\n  \
kbs now --json                   machine-readable JSON for agents\n  \
kbs now --text                   human-readable text lines\n  \
kbs now --raw                    titles only, no summaries\n  \
kbs now --status all             every status, not just in-progress"
    )]
    RightNow {
        /// Maximum number of issues to show. Default: 30 when listing the board.
        #[arg(long)]
        limit: Option<usize>,
        /// Show every issue, ignoring the default limit.
        #[arg(long)]
        all: bool,
        /// Show a reverse-chronological list instead of a hierarchy.
        #[arg(long)]
        list: bool,
        /// Show only the named issues, without descendants.
        #[arg(long = "no-recursive")]
        no_recursive: bool,
        /// Expand all tree nodes by default.
        #[arg(long)]
        expanded: bool,
        /// Collapse all tree nodes by default.
        #[arg(long)]
        collapsed: bool,
        /// Show titles only, without right-now summaries.
        #[arg(long)]
        raw: bool,
        /// Emit YAML output (default when no format flag is set).
        #[arg(long)]
        yaml: bool,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
        /// Emit human-readable text lines.
        #[arg(long)]
        text: bool,
        /// Status filter. Default: in_progress. Use all for every status.
        #[arg(long)]
        status: Option<String>,
        /// Clear right_now_summary and right_now_updated_at across the board.
        #[arg(long)]
        purge: bool,
        /// Issue identifiers to show. Default: recently-updated issues.
        #[arg(value_name = "ISSUE")]
        issue_ids: Vec<String>,
    },
    /// Generate on-demand standup reports from right-now facts.
    #[command(after_help = "Examples:\n  \
kbs standup                              board-wide meeting script\n  \
kbs standup --profile director-brief     executive brief\n  \
kbs standup kbs-abc kbs-def              scoped report\n  \
kbs standup kbs-abc --no-recursive       selected issues only\n  \
kbs standup --rollup project             one bullet per virtual project\n  \
kbs standup kbs-abc --json               machine-readable JSON")]
    Standup {
        /// Standup profile (default: meeting-script).
        #[arg(long)]
        profile: Option<String>,
        /// Standup window mode: rolling or calendar.
        #[arg(long)]
        window: Option<String>,
        /// Rolling lookback duration (for example 24h or 1d).
        #[arg(long)]
        lookback: Option<String>,
        /// Bundle Friday-Sunday into Monday completed bucket in calendar mode.
        #[arg(long = "skip-weekends")]
        skip_weekends: bool,
        /// Disable weekend bundling in calendar mode.
        #[arg(long = "no-skip-weekends")]
        no_skip_weekends: bool,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
        /// Show only the named issues, without descendants.
        #[arg(long = "no-recursive")]
        no_recursive: bool,
        /// Today rollup mode: flat, project, or tree.
        #[arg(long)]
        rollup: Option<String>,
        /// Issue identifiers to scope the report. Default: in-progress and blocked issues.
        #[arg(value_name = "ISSUE")]
        issue_ids: Vec<String>,
    },
    /// Jira synchronization commands.
    Jira {
        #[command(subcommand)]
        command: JiraCommands,
    },
    /// Snyk vulnerability synchronization commands.
    Snyk {
        #[command(subcommand)]
        command: SnykCommands,
    },
    /// GitHub security synchronization commands.
    #[command(name = "github", visible_alias = "gh")]
    GithubSecurity {
        #[command(subcommand)]
        command: GithubSecurityCommands,
    },
    /// Migrate Beads issues into Kanbus.
    Migrate {
        /// Migration target. `project-id` writes a fresh project_id into
        /// .kanbus.yml when it is absent. Omit to migrate Beads issues.
        #[arg(value_parser = ["project-id"])]
        target: Option<String>,
        /// Import Beads issues into an already initialized project.
        /// Repeatable: safely re-runs and overwrites matching issue JSON files.
        #[arg(long = "into-existing")]
        into_existing: bool,
    },
    /// Run environment diagnostics.
    Doctor,
    /// Run the daemon server.
    Daemon {
        /// Repository root path.
        #[arg(long)]
        root: String,
    },
    /// Manage wiki pages.
    Wiki {
        #[command(subcommand)]
        command: WikiCommands,
    },
    /// File edit commands mirroring the Anthropic text editor tool.
    Edit {
        #[command(subcommand)]
        command: EditCommands,
    },
    /// Console helpers.
    Console {
        #[command(subcommand)]
        command: ConsoleCommands,
    },
    /// Realtime gossip commands.
    Gossip {
        #[command(subcommand)]
        command: GossipCommands,
    },
    /// Overlay cache commands.
    Overlay {
        #[command(subcommand)]
        command: OverlayCommands,
    },
    /// Lifecycle hook commands.
    Hooks {
        #[command(subcommand)]
        command: HooksCommands,
    },
    /// Policy management commands.
    Policy {
        #[command(subcommand)]
        command: PolicyCommands,
    },
    /// Cloud auth/token helper commands.
    Cloud {
        #[command(subcommand)]
        command: CloudCommands,
    },
    /// Report daemon status.
    #[command(name = "daemon-status")]
    DaemonStatus,
    /// Stop the daemon process.
    #[command(name = "daemon-stop")]
    DaemonStop,
    /// Summarize an issue
    Summarize {
        identifier: String,
        #[arg(long)]
        dry_run: bool,
    },
    /// Show LLM cost
    Cost {
        #[arg(long)]
        days: Option<u32>,
    },
}

fn is_help_request(kind: ErrorKind) -> bool {
    matches!(
        kind,
        ErrorKind::DisplayHelp
            | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
            | ErrorKind::DisplayVersion
    )
}

fn merge_issue_views(mut beads: IssueData, project: IssueData) -> IssueData {
    let mut dependency_keys: HashSet<(String, String)> = beads
        .dependencies
        .iter()
        .map(|link| (link.target.clone(), link.dependency_type.clone()))
        .collect();
    for link in project.dependencies {
        let key = (link.target.clone(), link.dependency_type.clone());
        if dependency_keys.insert(key) {
            beads.dependencies.push(link);
        }
    }

    // Parent: prefer beads, otherwise inherit project parent.
    if beads.parent.is_none() {
        beads.parent = project.parent;
    }

    let mut comment_keys: HashSet<String> = HashSet::new();
    for comment in &beads.comments {
        let key = comment.id.clone().unwrap_or_else(|| {
            format!(
                "{}|{}|{}",
                comment.author,
                get_comment_display_text(comment),
                comment.created_at
            )
        });
        comment_keys.insert(key);
    }
    for comment in project.comments {
        let key = comment.id.clone().unwrap_or_else(|| {
            format!(
                "{}|{}|{}",
                comment.author,
                get_comment_display_text(&comment),
                comment.created_at
            )
        });
        if comment_keys.insert(key.clone()) {
            beads.comments.push(comment);
        }
    }
    beads.comments.sort_by_key(|comment| comment.created_at);

    if beads.description.is_empty() && !project.description.is_empty() {
        beads.description = project.description;
    }
    if beads.labels.is_empty() && !project.labels.is_empty() {
        beads.labels = project.labels;
    }
    if beads.assignee.is_none() {
        beads.assignee = project.assignee;
    }
    if beads.creator.is_none() {
        beads.creator = project.creator;
    }

    for (key, value) in project.custom {
        beads.custom.entry(key).or_insert(value);
    }

    if project.updated_at > beads.updated_at {
        beads.updated_at = project.updated_at;
    }
    if beads.closed_at.is_none() {
        beads.closed_at = project.closed_at;
    }

    beads
}

#[derive(Debug, Subcommand)]
enum SetupCommands {
    /// Ensure AGENTS.md includes Kanbus guidance.
    Agents {
        /// Overwrite existing Kanbus section without prompting.
        #[arg(long)]
        force: bool,
    },
    /// Store an LLM API key once in ~/.kanbus.env for every project, or report where it resolves from.
    Ai {
        /// API key value. Prefer the interactive prompt or --from-stdin so the key does not land in shell history.
        #[arg(long)]
        key: Option<String>,
        /// Read the key from the first line of standard input.
        #[arg(long)]
        from_stdin: bool,
        /// Environment variable name to store.
        #[arg(long, default_value = crate::ai_credentials::DEFAULT_API_KEY_VARIABLE)]
        variable: String,
        /// Report where the key currently resolves from. Never prints the key.
        #[arg(long)]
        status: bool,
    },
    /// Store any Kanbus environment value once in ~/.kanbus.env for every project, or report where it resolves from.
    Env {
        /// Environment variable name to store.
        #[arg(value_name = "NAME")]
        name: String,
        /// Value to store. Prefer the interactive prompt or --from-stdin so the value does not land in shell history.
        #[arg(long)]
        value: Option<String>,
        /// Read the value from the first line of standard input.
        #[arg(long)]
        from_stdin: bool,
        /// Report where the value currently resolves from. Never prints the value.
        #[arg(long)]
        status: bool,
    },
}

#[derive(Debug, Subcommand)]
enum MethodologyCommands {
    /// List the configured methodologies, then the built-ins that are not active.
    List,
    /// Show the rendered guidance of a methodology.
    Show {
        /// Methodology name.
        #[arg(value_name = "METHODOLOGY")]
        methodology: String,
    },
    /// Run a tool declared by a configured methodology bundle, from the repository root.
    Run {
        /// Methodology name.
        #[arg(value_name = "METHODOLOGY")]
        methodology: String,
        /// Tool name declared in the methodology's frontmatter.
        #[arg(value_name = "TOOL")]
        tool: String,
        /// Arguments passed to the tool unchanged.
        #[arg(
            value_name = "ARGS",
            trailing_var_arg = true,
            allow_hyphen_values = true
        )]
        tool_arguments: Vec<String>,
    },
}

#[derive(Debug, Subcommand)]
enum JiraCommands {
    /// Pull issues from Jira into Kanbus.
    Pull {
        /// Show what would be done without writing any files.
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Debug, Subcommand)]
enum SnykCommands {
    /// Pull vulnerabilities from Snyk into Kanbus as bug issues.
    Pull {
        /// Show what would be done without writing any files.
        #[arg(long)]
        dry_run: bool,
        /// Override minimum severity (critical, high, medium, low).
        #[arg(long)]
        min_severity: Option<String>,
        /// Override Snyk org ID.
        #[arg(long)]
        org_id: Option<String>,
        /// Override parent epic issue ID to attach bugs to.
        #[arg(long)]
        parent_epic: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
enum EditCommands {
    /// View file contents or list directory.
    View {
        /// File or directory path.
        path: String,
        /// Start and end line numbers (1-indexed; -1 for end).
        #[arg(long = "view-range", num_args = 2)]
        view_range: Option<Vec<i32>>,
    },
    /// Replace exact text in file (must match exactly one location).
    #[command(name = "str-replace")]
    StrReplace {
        /// File path.
        path: String,
        /// Exact text to replace.
        #[arg(long = "old-str")]
        old_str: String,
        /// Replacement text.
        #[arg(long = "new-str")]
        new_str: String,
    },
    /// Create a new file with the given content.
    Create {
        /// File path.
        path: String,
        /// Content to write.
        #[arg(long = "file-text")]
        file_text: String,
    },
    /// Insert text after the given line number (0 = beginning).
    Insert {
        /// File path.
        path: String,
        /// Line number after which to insert.
        #[arg(long = "insert-line")]
        insert_line: i32,
        /// Text to insert.
        #[arg(long = "insert-text")]
        insert_text: String,
    },
}

#[derive(Debug, Subcommand)]
enum GithubSecurityCommands {
    /// Dependabot synchronization commands.
    Dependabot {
        #[command(subcommand)]
        command: DependabotCommands,
    },
}

#[derive(Debug, Subcommand)]
enum DependabotCommands {
    /// Pull Dependabot alerts from GitHub into Kanbus.
    Pull {
        /// Show what would be done without writing any files.
        #[arg(long)]
        dry_run: bool,
        /// Override GitHub repository slug (owner/repo).
        #[arg(long)]
        repo: Option<String>,
        /// Override minimum severity (critical, high, medium, low).
        #[arg(long)]
        min_severity: Option<String>,
        /// Override Dependabot alert state filter.
        #[arg(long)]
        state: Option<String>,
        /// Override parent epic issue ID to attach findings to.
        #[arg(long)]
        parent_epic: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
enum WikiCommands {
    /// Render a wiki page.
    Render {
        /// Wiki page path.
        page: String,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
        /// Emit Markus HTML after Jinja evaluation.
        #[arg(long)]
        html: bool,
    },
    /// List wiki pages.
    List {
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
        /// Maximum pages to display (0 for no limit).
        #[arg(long, default_value_t = 0)]
        limit: usize,
    },
    /// Search wiki pages by path, title, and body.
    Search {
        /// Case-insensitive search string.
        query: String,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
        /// Maximum pages to display (0 for no limit).
        #[arg(long, default_value_t = 0)]
        limit: usize,
    },
    /// Create the wiki directory and a stub index page.
    Init,
    /// Show raw wiki page source without rendering templates.
    Show {
        /// Wiki page path.
        page: String,
    },
    /// Validate wiki-internal markdown links across the wiki tree.
    Lint,
    /// Validate the wiki tree (alias for wiki lint).
    Check,
}

#[derive(Debug, Subcommand)]
enum PolicyCommands {
    /// Check policies against an issue.
    Check {
        /// Issue identifier to check policies against.
        identifier: String,
    },
    /// Run non-blocking policy guidance against an issue.
    Guide {
        /// Issue identifier to evaluate guidance against.
        identifier: String,
    },
    /// List all loaded policy files.
    List,
    /// List available policy steps.
    Steps {
        /// Filter by category (given, when, then).
        #[arg(long)]
        category: Option<String>,
        /// Filter by search term.
        #[arg(long)]
        search: Option<String>,
    },
    /// Validate all policy files for syntax errors.
    Validate,
}

#[derive(Debug, Subcommand)]
enum CloudCommands {
    /// Manage cloud API tokens used by CLI MQTT clients.
    Token {
        #[command(subcommand)]
        command: CloudTokenCommands,
    },
}

#[derive(Debug, Subcommand)]
enum CloudTokenCommands {
    /// Create a scoped API token.
    Create {
        /// Base API URL, e.g. https://...execute-api.../dev
        #[arg(long = "base-url", value_name = "URL")]
        base_url: Option<String>,
        /// Cognito ID token for admin API authentication.
        #[arg(long = "id-token", value_name = "JWT")]
        id_token: Option<String>,
        /// Tenant account scope.
        #[arg(long)]
        account: String,
        /// Tenant project scope.
        #[arg(long)]
        project: String,
        /// Comma-separated scopes (subscribe,read,publish).
        #[arg(long, default_value = "subscribe")]
        scopes: String,
        /// Token expiration in days.
        #[arg(long, default_value_t = 90)]
        days: u16,
    },
    /// List tokens (optionally filtered by tenant).
    List {
        /// Base API URL, e.g. https://...execute-api.../dev
        #[arg(long = "base-url", value_name = "URL")]
        base_url: Option<String>,
        /// Cognito ID token for admin API authentication.
        #[arg(long = "id-token", value_name = "JWT")]
        id_token: Option<String>,
        /// Optional account filter.
        #[arg(long)]
        account: Option<String>,
        /// Optional project filter.
        #[arg(long)]
        project: Option<String>,
    },
    /// Revoke a token by id.
    Revoke {
        /// Base API URL, e.g. https://...execute-api.../dev
        #[arg(long = "base-url", value_name = "URL")]
        base_url: Option<String>,
        /// Cognito ID token for admin API authentication.
        #[arg(long = "id-token", value_name = "JWT")]
        id_token: Option<String>,
        /// Token id (with or without kbt_ prefix).
        token_id: String,
    },
}

#[derive(Debug, Subcommand)]
enum ConsoleCommands {
    /// Emit a JSON snapshot for the console.
    Snapshot,
    /// Stream browser console logs to a local file.
    Log {
        /// Output file path.
        #[arg(long, value_name = "PATH")]
        output: Option<String>,
        /// Console telemetry URL override.
        #[arg(long, value_name = "URL")]
        url: Option<String>,
    },
    /// Focus on an issue and its descendants in the console.
    Focus {
        /// Issue identifier to focus on.
        identifier: String,
        /// Optional comment ID to scroll to within the focused issue.
        #[arg(long)]
        comment: Option<String>,
    },
    /// Clear the current focus filter and return to the main board view.
    Unfocus,
    /// Switch between Initiatives/Epics/Issues view modes.
    View {
        /// View mode to switch to: initiatives, epics, or issues.
        mode: String,
    },
    /// Set or clear the search query.
    Search {
        /// Search query text.
        query: Option<String>,
        /// Clear the search query.
        #[arg(long)]
        clear: bool,
    },
    /// Maximize the detail panel.
    Maximize,
    /// Restore the detail panel to normal size.
    Restore,
    /// Close the detail panel.
    CloseDetail,
    /// Toggle the settings panel.
    ToggleSettings,
    /// Reload the console page.
    Reload,
    /// Update a specific setting value.
    SetSetting {
        /// Setting key.
        key: String,
        /// Setting value.
        value: String,
    },
    /// Collapse a board column.
    CollapseColumn {
        /// Column name to collapse.
        column: String,
    },
    /// Expand a board column.
    ExpandColumn {
        /// Column name to expand.
        column: String,
    },
    /// Select and navigate to an issue.
    Select {
        /// Issue identifier to select.
        identifier: String,
    },
    /// Print a human-readable summary of the current console UI state.
    Status,
    /// Query a specific piece of console UI state.
    Get {
        /// State field to query: focus, view, or search.
        field: String,
    },
    /// Capture a PNG screenshot of the console board.
    Screenshot {
        /// Output file path (default: kanbus-board.png in the current directory).
        #[arg(long, short = 'o', value_name = "PATH")]
        output: Option<String>,
        /// Appearance mode for the board (light or dark; default light for reproducible captures).
        #[arg(long, value_name = "MODE", default_value = "light")]
        mode: String,
        /// Board type filter: initiatives, epics, issues, or all (console ?type=all).
        #[arg(long, value_name = "VIEW")]
        view: Option<String>,
        /// Expand every collapsed status column before capture.
        #[arg(long, action = clap::ArgAction::SetTrue)]
        expand_all: bool,
        /// Expand a status column before capture (repeatable).
        #[arg(long = "expand", value_name = "COLUMN")]
        expand_columns: Vec<String>,
        /// Collapse a status column before capture (repeatable).
        #[arg(long = "collapse", value_name = "COLUMN")]
        collapse_columns: Vec<String>,
    },
}

#[derive(Debug, Subcommand)]
enum GossipCommands {
    /// Run a local UDS gossip broker.
    Broker {
        /// Optional socket path override.
        #[arg(long, value_name = "PATH")]
        socket: Option<std::path::PathBuf>,
    },
    /// Watch gossip notifications and update overlays.
    Watch {
        /// Filter to a single project label.
        #[arg(long = "project")]
        project: Option<String>,
        /// Transport override: auto, uds, or mqtt.
        #[arg(long)]
        transport: Option<String>,
        /// Broker override: auto, off, mqtt://... or mqtts://...
        #[arg(long)]
        broker: Option<String>,
        /// Force autostart on.
        #[arg(long, action = clap::ArgAction::SetTrue, conflicts_with = "no_autostart")]
        autostart: bool,
        /// Force autostart off.
        #[arg(long = "no-autostart", action = clap::ArgAction::SetTrue)]
        no_autostart: bool,
        /// Keep the broker running after exit.
        #[arg(long, action = clap::ArgAction::SetTrue, conflicts_with = "no_keepalive")]
        keepalive: bool,
        /// Stop the broker on exit.
        #[arg(long = "no-keepalive", action = clap::ArgAction::SetTrue)]
        no_keepalive: bool,
        /// Print each received envelope as JSON (NDJSON) to stdout.
        #[arg(long = "print", action = clap::ArgAction::SetTrue)]
        print_envelopes: bool,
    },
}

#[derive(Debug, Subcommand)]
enum OverlayCommands {
    /// Sweep overlay cache entries.
    Gc {
        /// Filter to a single project label.
        #[arg(long = "project")]
        project: Option<String>,
        /// Sweep all labeled projects.
        #[arg(long)]
        all: bool,
    },
    /// Reconcile overlay snapshots against canonical issue files.
    Reconcile {
        /// Filter to a single project label.
        #[arg(long = "project")]
        project: Option<String>,
        /// Reconcile all labeled projects.
        #[arg(long)]
        all: bool,
        /// Remove fields from speculative overrides once canonical data matches.
        #[arg(long, action = clap::ArgAction::SetTrue)]
        prune: bool,
        /// Show what would change without writing files.
        #[arg(long = "dry-run", action = clap::ArgAction::SetTrue)]
        dry_run: bool,
    },
    /// Install git hooks that run overlay reconcile + GC.
    #[command(name = "install-hooks")]
    InstallHooks,
}

#[derive(Debug, Subcommand)]
enum HooksCommands {
    /// List configured lifecycle hooks and built-in providers.
    List,
    /// Validate hook commands, IDs, and event bindings.
    Validate,
    /// Approve the hooks this repository defines so they may run on this machine.
    Trust,
    /// Withdraw approval of this repository's hooks.
    Untrust,
}

#[derive(Debug, Subcommand)]
enum CommentCommands {
    /// Update a comment by id prefix.
    Update {
        /// Issue identifier.
        identifier: String,
        /// Comment id (full or prefix).
        comment_id: String,
        /// Updated comment text.
        #[arg(required = false)]
        text: Vec<String>,
        /// Agent platform identifier for provenance metadata.
        #[arg(long = "agent-platform")]
        agent_platform: Option<String>,
        /// Agent model identifier for provenance metadata.
        #[arg(long = "agent-model")]
        agent_model: Option<String>,
        /// Agent session or bot name for provenance metadata.
        #[arg(long = "agent-name")]
        agent_name: Option<String>,
        /// Agent settings JSON object for provenance metadata.
        #[arg(long = "agent-settings")]
        agent_settings: Option<String>,
    },
    /// Delete a comment by id prefix.
    Delete {
        /// Issue identifier.
        identifier: String,
        /// Comment id (full or prefix).
        comment_id: String,
    },
    /// Ensure comment ids exist for legacy comments.
    #[command(name = "ensure-ids")]
    EnsureIds {
        /// Issue identifier.
        identifier: String,
    },
}

#[derive(Debug, Subcommand)]
enum BulkCommands {
    /// Update multiple issues selected by IDs and/or filters.
    Update {
        /// Explicit issue identifiers (repeatable).
        #[arg(long = "id")]
        ids: Vec<String>,
        /// Restrict matches to issue type.
        #[arg(long = "where-type")]
        where_type: Option<String>,
        /// Restrict matches to issue status.
        #[arg(long = "where-status")]
        where_status: Option<String>,
        /// Set status on matched issues.
        #[arg(long = "set-status")]
        set_status: Option<String>,
        /// Set assignee on matched issues.
        #[arg(long = "set-assignee")]
        set_assignee: Option<String>,
        /// Bypass validation checks.
        #[arg(long = "no-validate")]
        no_validate: bool,
    },
}

/// Output produced by a CLI command.
#[derive(Debug, Default)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
}

/// Run the CLI with explicit arguments.
///
/// # Arguments
///
/// * `args` - Command line arguments.
/// * `cwd` - Working directory for the command.
///
/// # Errors
///
/// Returns `KanbusError` if execution fails.
pub fn run_from_args<I, T>(args: I, cwd: &Path) -> Result<(), KanbusError>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let output = run_from_args_with_output(args, cwd)?;
    if !output.stdout.is_empty() {
        let mut stdout = std::io::stdout();
        stdout
            .write_all(output.stdout.as_bytes())
            .map_err(|error| KanbusError::Io(error.to_string()))?;
        if !output.stdout.ends_with('\n') {
            stdout
                .write_all(b"\n")
                .map_err(|error| KanbusError::Io(error.to_string()))?;
        }
        stdout.flush().ok();
    }
    if !output.stderr.is_empty() {
        let mut stderr = std::io::stderr();
        stderr
            .write_all(output.stderr.as_bytes())
            .map_err(|error| KanbusError::Io(error.to_string()))?;
        stderr.flush().ok();
    }
    Ok(())
}

/// Run the CLI with explicit arguments and capture stdout output.
///
/// # Arguments
///
/// * `args` - Command line arguments.
/// * `cwd` - Working directory for the command.
///
/// # Errors
///
/// Returns `KanbusError` if execution fails.
const MAXIMUM_CONCURRENT_MODIFICATION_ATTEMPTS: u32 = 8;
const CONCURRENT_MODIFICATION_MESSAGE_PREFIX: &str = "concurrent modification";

/// Runs a command, and re-runs it from a fresh read when another writer changed the issue
/// between this command's read and its write. Mutations are all-or-nothing, so a refused
/// attempt leaves nothing behind to undo.
pub fn machine_readable_error_line(error: &KanbusError) -> String {
    serde_json::json!({ "error": error.to_string() }).to_string()
}

pub fn run_from_args_with_output<I, T>(args: I, cwd: &Path) -> Result<CommandOutput, KanbusError>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let args_vec: Vec<OsString> = args.into_iter().map(Into::into).collect();
    let mut attempt = 1;
    loop {
        let result = run_from_arguments_once(args_vec.clone(), cwd);
        let lost_race = matches!(
            &result,
            Err(KanbusError::IssueOperation(message))
                if message.starts_with(CONCURRENT_MODIFICATION_MESSAGE_PREFIX)
        );
        if !lost_race || attempt >= MAXIMUM_CONCURRENT_MODIFICATION_ATTEMPTS {
            return result;
        }
        let backoff_milliseconds = 15 * u64::from(attempt) + u64::from(std::process::id() % 23);
        std::thread::sleep(std::time::Duration::from_millis(backoff_milliseconds));
        attempt += 1;
    }
}

fn run_from_arguments_once(
    args_vec: Vec<OsString>,
    cwd: &Path,
) -> Result<CommandOutput, KanbusError> {
    start_stderr_capture();
    let beads_flag = args_vec.iter().any(|arg| arg == "--beads");
    let cli = match Cli::try_parse_from(&args_vec) {
        Ok(parsed) => parsed,
        Err(error) => {
            let rendered = error.render().to_string();
            let captured_stderr = take_captured_stderr().unwrap_or_default();
            if is_help_request(error.kind()) {
                return Ok(CommandOutput {
                    stdout: rendered,
                    stderr: captured_stderr,
                });
            }
            return Err(KanbusError::IssueOperation(rendered));
        }
    };
    let root = resolve_root(cwd);
    let root = if matches!(&cli.command, Commands::Router { .. }) {
        crate::router::resolve_router_root(&root)?
    } else {
        root
    };
    let root = canonicalize_path(&root).unwrap_or(root);
    let configuration_path = locate_configuration_path(&root)?;
    if let Some(configuration_path) = configuration_path.as_ref() {
        load_repository_environment(configuration_path.parent().unwrap_or(&root));
    }
    if should_enforce_kanbus_version(&cli.command) {
        enforce_kanbus_version(&root, env!("GIT_VERSION"))
            .map_err(|error| KanbusError::IssueOperation(error.message().to_string()))?;
    }
    let context = match configuration_path {
        Some(configuration_path) => Some(ProjectContext::from_configuration_path(
            &root,
            configuration_path,
        )?),
        None => None,
    };
    if let Some(context) = context.as_ref() {
        crate::daemon_paths::remember_project_directory(context);
    }
    let (beads_mode, beads_forced) = resolve_beads_mode(context.as_ref(), beads_flag);
    let no_guidance = cli.no_guidance;
    let no_hooks = cli.no_hooks;
    maybe_prompt_project_repair(&cli.command, context.as_ref())?;
    let stdout = execute_command(
        cli.command,
        &root,
        context.as_ref(),
        beads_mode,
        beads_forced,
        no_guidance,
        no_hooks,
    );
    crate::gossip::finish_pending_realtime_publishes();
    let captured_stderr = take_captured_stderr().unwrap_or_default();
    let stdout = stdout?;

    Ok(CommandOutput {
        stdout: stdout.unwrap_or_default(),
        stderr: captured_stderr,
    })
}

fn resolve_beads_mode(context: Option<&ProjectContext>, beads_flag: bool) -> (bool, bool) {
    if beads_flag {
        return (true, true);
    }
    match context {
        Some(context) => (context.configuration.beads_compatibility, false),
        None => (false, false),
    }
}

fn load_issues_for_display(
    beads_mode: bool,
    lookup_root: &Path,
    lookup_context: Option<&ProjectContext>,
) -> Option<Vec<IssueData>> {
    if beads_mode {
        return None;
    }
    let lookup_context = lookup_context?;
    crate::console_backend::FileStore::new(lookup_root)
        .load_issues(&lookup_context.configuration)
        .ok()
}

fn beads_root(root: &Path, context: Option<&ProjectContext>) -> std::path::PathBuf {
    match context {
        Some(context) => context.repository_root.clone(),
        None => root.to_path_buf(),
    }
}

fn is_valid_environment_variable_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_uppercase() => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// Decide which project label `create` writes to.
///
/// An explicit `--project` always wins. `--local` without `--project` stays in
/// the current project's local directory, so `new_issue_project` is not
/// consulted. Otherwise `new_issue_project` applies: a label routes to that
/// project and `ask` prompts for one. No value means the current project.
///
/// # Errors
/// Returns `KanbusError` when `ask` cannot prompt (non-interactive session) or
/// the answer names no project.
fn resolve_create_project(
    context: &ProjectContext,
    explicit: Option<String>,
    local: bool,
) -> Result<Option<String>, KanbusError> {
    if explicit.is_some() {
        return Ok(explicit);
    }
    if local {
        return Ok(None);
    }
    match context.configuration.new_issue_project.as_deref() {
        None => return Ok(None),
        Some("ask") => {}
        Some(label) => return Ok(Some(label.to_string())),
    }
    let labels: Vec<String> = context
        .labeled_projects()?
        .into_iter()
        .map(|project| project.label)
        .collect();
    let available = labels.join(", ");
    let non_interactive = std::env::var("KANBUS_NON_INTERACTIVE").ok().as_deref() == Some("1")
        || !terminal_is_interactive();
    if non_interactive {
        return Err(KanbusError::IssueOperation(format!(
            "new_issue_project is 'ask' but this session is not interactive. \
             Re-run with --project <label> (available: {available})."
        )));
    }
    eprintln!("Projects:");
    for label in &labels {
        eprintln!("  {label}");
    }
    eprint!("Create the issue in which project: ");
    std::io::stderr().flush().ok();
    let mut input = String::new();
    let bytes = std::io::stdin()
        .read_line(&mut input)
        .map_err(|error| KanbusError::Io(error.to_string()))?;
    if bytes == 0 {
        return Err(KanbusError::IssueOperation(format!(
            "no project selected. Re-run with --project <label> (available: {available})."
        )));
    }
    let answer = input.trim().to_string();
    if !labels.contains(&answer) {
        return Err(KanbusError::IssueOperation(format!(
            "unknown project: {answer} (available: {available})"
        )));
    }
    Ok(Some(answer))
}

/// Resolve where a value currently resolves from and format the `--status`
/// output shared by `setup ai` and `setup env`.
fn format_setup_env_status(root: &Path, variable: &str, not_set_hint: &str) -> String {
    let repository_root = get_configuration_path(root)
        .ok()
        .and_then(|path| path.parent().map(std::path::PathBuf::from));
    let source =
        crate::ai_credentials::resolve_api_key_source(repository_root.as_deref(), variable);
    let mut output = format!(
        "{variable}: {}\nLookup order: shell environment, then ~/.kanbus.env, then <repo>/.env",
        source.describe()
    );
    if source == crate::ai_credentials::CredentialSource::None {
        output.push('\n');
        output.push_str(not_set_hint);
    }
    output
}

/// Shared implementation behind `setup ai` and `setup env`: validates the
/// variable name, resolves a value from `--<value-flag>` / `--from-stdin` /
/// an interactive hidden prompt, and writes it to `~/.kanbus.env`.
///
/// # Arguments
/// * `root` - Repository root, used to resolve the project `.env` for `--status`.
/// * `value` - Value passed directly (e.g. `--key` or `--value`).
/// * `from_stdin` - Whether to read the value from the first line of stdin.
/// * `variable` - Environment variable name to store.
/// * `status` - Whether to report the current source instead of writing.
/// * `no_value_message` - Error message when no value is available non-interactively.
/// * `empty_value_message` - Error message when the resolved value is empty.
/// * `not_set_hint` - Extra `--status` line shown when nothing is configured.
#[allow(clippy::too_many_arguments)]
fn execute_setup_env_value(
    root: &Path,
    value: Option<String>,
    from_stdin: bool,
    variable: String,
    status: bool,
    no_value_message: &str,
    empty_value_message: &str,
    not_set_hint: &str,
) -> Result<Option<String>, KanbusError> {
    if !is_valid_environment_variable_name(&variable) {
        return Err(KanbusError::IssueOperation(format!(
            "invalid variable name: {variable}"
        )));
    }

    if status {
        return Ok(Some(format_setup_env_status(root, &variable, not_set_hint)));
    }

    let resolved_value = if let Some(value) = value {
        value
    } else if from_stdin {
        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .map_err(|error| KanbusError::Io(error.to_string()))?;
        input.trim().to_string()
    } else if terminal_is_interactive() {
        rpassword::prompt_password(format!("Enter {variable}: "))
            .map_err(|error| KanbusError::Io(error.to_string()))?
            .trim()
            .to_string()
    } else {
        return Err(KanbusError::IssueOperation(no_value_message.to_string()));
    };

    if resolved_value.is_empty() {
        return Err(KanbusError::IssueOperation(empty_value_message.to_string()));
    }

    let congregation_path = crate::config_loader::congregation_env_path();
    crate::ai_credentials::write_congregation_env_value(
        &congregation_path,
        &variable,
        &resolved_value,
    )?;

    Ok(Some(format!(
        "Saved {variable} to ~/.kanbus.env (mode 600). A project .env or your shell environment can override it per project."
    )))
}

fn execute_setup_ai(
    root: &Path,
    key: Option<String>,
    from_stdin: bool,
    variable: String,
    status: bool,
) -> Result<Option<String>, KanbusError> {
    execute_setup_env_value(
        root,
        key,
        from_stdin,
        variable,
        status,
        "no key provided; pass --key, --from-stdin, or run interactively",
        "API key value is empty",
        "Run 'kbs setup ai' (or 'kanbus setup ai') to store one in ~/.kanbus.env.",
    )
}

const LLM_PROVIDER_DISCLOSURE: &str =
    "Kanbus sends issue text to your LLM provider to write summaries; see docs/DATA_FLOW.md.";

const INIT_SUMMARY: &str = r#"Initialized Kanbus in this repository.
  project/        your board: issues, their history and a wiki
  .kanbus.yml     board configuration
  kanbus-version  the Kanbus release this board expects
  .claude/, .vscode/, .cursorignore
                  keep AI assistants and editors out of the raw board files
  CONTRIBUTING_AGENT.template.md
                  instructions for coding agents, used by "kbs setup agents"
  .gitignore      ignores temporary board files
Next: create your first issue with: kbs create "My first task""#;

/// Offers to store an LLM provider key right after `init`. Non-interactive runs only print a
/// one-line hint so scripts and CI never block.
fn offer_llm_provider_setup(root: &Path) -> Result<(), KanbusError> {
    let interactive = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
    if !interactive {
        crate::rich_text_signals::emit_stderr_message(
            "Hint: no OPENAI_API_KEY found. Run \"kbs setup ai\" to store one in ~/.kanbus.env.",
        );
        return Ok(());
    }
    eprintln!("{LLM_PROVIDER_DISCLOSURE}");
    eprint!("Set up your LLM provider now? [Y/n] ");
    let mut answer = String::new();
    std::io::stdin()
        .read_line(&mut answer)
        .map_err(|error| KanbusError::Io(error.to_string()))?;
    if matches!(answer.trim().to_ascii_lowercase().as_str(), "n" | "no") {
        eprintln!("Skipped. Run \"kbs setup ai\" whenever you are ready.");
        return Ok(());
    }
    if let Some(message) = execute_setup_ai(
        root,
        None,
        false,
        crate::ai_credentials::DEFAULT_API_KEY_VARIABLE.to_string(),
        false,
    )? {
        println!("{message}");
    }
    Ok(())
}

fn execute_setup_env(
    root: &Path,
    name: String,
    value: Option<String>,
    from_stdin: bool,
    status: bool,
) -> Result<Option<String>, KanbusError> {
    let not_set_hint = format!(
        "Run 'kbs setup env {name}' (or 'kanbus setup env {name}') to store one in ~/.kanbus.env."
    );
    execute_setup_env_value(
        root,
        value,
        from_stdin,
        name,
        status,
        "no value provided; pass --value, --from-stdin, or run interactively",
        "value is empty",
        &not_set_hint,
    )
}

fn without_runtime_annotations(issue: &IssueData) -> IssueData {
    let mut cleaned = issue.clone();
    cleaned.custom.remove("project_label");
    cleaned.custom.remove("source");
    cleaned
}

fn machine_readable_issue_json(issue: Option<&IssueData>) -> String {
    serde_json::to_string_pretty(&issue.map(without_runtime_annotations))
        .expect("failed to serialize issue")
}

fn should_check_project_structure(command: &Commands) -> bool {
    should_enforce_kanbus_version(command)
}

fn should_enforce_kanbus_version(command: &Commands) -> bool {
    !matches!(
        command,
        Commands::Init { .. }
            | Commands::Setup { .. }
            | Commands::Repair { .. }
            | Commands::Edit { .. }
    )
}

fn maybe_prompt_project_repair(
    command: &Commands,
    context: Option<&ProjectContext>,
) -> Result<(), KanbusError> {
    if !should_check_project_structure(command) {
        return Ok(());
    }
    let plan = match detect_repairable_project_issues_with_context(context, true)? {
        Some(plan) => plan,
        None => return Ok(()),
    };

    if std::env::var("KANBUS_FORCE_INTERACTIVE").is_err()
        && (!std::io::stdin().is_terminal() || !std::io::stdout().is_terminal())
    {
        return Ok(());
    }

    let mut missing = Vec::new();
    if plan.missing_project_dir {
        missing.push("project/");
    }
    if plan.missing_issues_dir {
        missing.push("project/issues");
    }
    if plan.missing_events_dir {
        missing.push("project/events");
    }

    eprint!(
        "Project structure incomplete (missing: {}). Repair now? [y/N] ",
        missing.join(", ")
    );
    use std::io::Write;
    std::io::stderr().flush().ok();

    let mut input = String::new();
    std::io::stdin().read_line(&mut input).ok();
    let reply = input.trim().to_ascii_lowercase();
    if reply == "y" || reply == "yes" {
        repair_project_structure(&plan)?;
        eprintln!("Project structure repaired.");
    }
    Ok(())
}

/// Returns true when delete may show prompts: TTY or KANBUS_FORCE_INTERACTIVE=1.
fn delete_terminal_is_interactive() -> bool {
    if env::var("KANBUS_FORCE_INTERACTIVE").ok().as_deref() == Some("1") {
        return true;
    }
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

fn deprecated_console_control_error(command: &str) -> KanbusError {
    KanbusError::IssueOperation(format!(
        "`kbs console {command}` is deprecated. UI control commands are being migrated to the pub/sub convention and are temporarily unavailable."
    ))
}

fn deprecated_create_focus_error() -> KanbusError {
    KanbusError::IssueOperation(
        "`kbs create --focus` is deprecated. UI control commands are being migrated to the pub/sub convention and are temporarily unavailable.".to_string(),
    )
}

fn run_lifecycle_hooks_for_context(
    root: &Path,
    context: Option<&ProjectContext>,
    phase: HookPhase,
    event: HookEvent,
    operation: serde_json::Value,
    issues_for_policy: &[IssueData],
    options: HookExecutionOptions,
) -> Result<(), KanbusError> {
    run_lifecycle_hooks_with_context(
        root,
        context,
        phase,
        event,
        operation,
        issues_for_policy,
        options,
    )
}

fn execute_command(
    command: Commands,
    root: &Path,
    context: Option<&ProjectContext>,
    beads_mode: bool,
    _beads_forced: bool,
    no_guidance: bool,
    no_hooks: bool,
) -> Result<Option<String>, KanbusError> {
    let root_for_beads = beads_root(root, context);
    let hook_options = HookExecutionOptions {
        beads_mode,
        no_hooks,
        no_guidance,
    };
    match command {
        Commands::Coordination { command } => {
            let operation = match command {
                CoordinationCommands::Claim {
                    resource,
                    owner,
                    claim_id,
                    revision,
                } => CoordinationOperation::Claim {
                    resource,
                    owner,
                    claim_id,
                    revision,
                },
                CoordinationCommands::Renew {
                    resource,
                    owner,
                    claim_id,
                    extend,
                } => CoordinationOperation::Renew {
                    resource,
                    owner,
                    claim_id,
                    extend,
                },
                CoordinationCommands::Release {
                    resource,
                    owner,
                    claim_id,
                } => CoordinationOperation::Release {
                    resource,
                    owner,
                    claim_id,
                },
                CoordinationCommands::Inspect { resource } => {
                    CoordinationOperation::Inspect { resource }
                }
                CoordinationCommands::PublishResult {
                    resource,
                    revision,
                    artifact,
                } => CoordinationOperation::PublishResult {
                    resource,
                    revision,
                    artifact,
                },
            };
            Ok(Some(run_coordination(root, operation)?))
        }
        Commands::Router { command } => {
            use crate::router::IssueRouterOperation;
            let operation = match command {
                RouterCommands::Plan { json } => IssueRouterOperation::Plan { json },
                RouterCommands::Run { once, watch } => {
                    if once == watch {
                        return Err(KanbusError::CommandFailure {
                            exit_code: 2,
                            message: "error: choose exactly one of --once or --watch".to_string(),
                        });
                    }
                    if once {
                        IssueRouterOperation::RunOnce
                    } else {
                        IssueRouterOperation::RunWatch
                    }
                }
                RouterCommands::Status => IssueRouterOperation::Status,
                RouterCommands::Stop => IssueRouterOperation::Stop,
                RouterCommands::Pause => IssueRouterOperation::Pause,
                RouterCommands::Resume => IssueRouterOperation::Resume,
                RouterCommands::Hold {
                    class,
                    provider_profile,
                } => IssueRouterOperation::Hold {
                    class,
                    provider_profile,
                },
                RouterCommands::Unhold {
                    class,
                    provider_profile,
                } => IssueRouterOperation::Unhold {
                    class,
                    provider_profile,
                },
                RouterCommands::Cancel { issue_id } => IssueRouterOperation::Cancel { issue_id },
                RouterCommands::Recover { issue_id } => IssueRouterOperation::Recover { issue_id },
            };
            Ok(Some(crate::router::execute_issue_router_operation(
                root, operation,
            )?))
        }
        Commands::Init { local } => {
            ensure_git_repository(root)?;
            initialize_project(root, local)?;
            let prompts_follow = terminal_is_interactive();
            if prompts_follow {
                println!("{INIT_SUMMARY}");
            }
            if crate::ai_credentials::resolve_api_key_source(
                Some(root),
                crate::ai_credentials::DEFAULT_API_KEY_VARIABLE,
            ) == crate::ai_credentials::CredentialSource::None
            {
                offer_llm_provider_setup(root)?;
            }
            Ok((!prompts_follow).then(|| INIT_SUMMARY.to_string()))
        }
        Commands::Repair { yes } => {
            let plan = detect_repairable_project_issues(root, false)?;
            let Some(plan) = plan else {
                return Ok(Some("Project structure is already healthy.".to_string()));
            };

            if !yes && std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
                let mut missing = Vec::new();
                if plan.missing_project_dir {
                    missing.push("project/");
                }
                if plan.missing_issues_dir {
                    missing.push("project/issues");
                }
                if plan.missing_events_dir {
                    missing.push("project/events");
                }
                eprint!(
                    "Project structure incomplete (missing: {}). Repair now? [y/N] ",
                    missing.join(", ")
                );
                use std::io::Write;
                std::io::stderr().flush().ok();

                let mut input = String::new();
                std::io::stdin().read_line(&mut input).ok();
                let reply = input.trim().to_ascii_lowercase();
                if reply != "y" && reply != "yes" {
                    return Ok(Some("Repair cancelled.".to_string()));
                }
            } else if !yes {
                return Err(KanbusError::IssueOperation(
                    "project structure requires repair (re-run with --yes)".to_string(),
                ));
            }

            repair_project_structure(&plan)?;
            Ok(Some("Project structure repaired.".to_string()))
        }
        Commands::Rekey { new_key, dry_run } => {
            let config =
                crate::config_loader::load_project_configuration(&get_configuration_path(root)?)?;
            let old_key = config.project_key.clone();

            let mut plan = crate::rekey::plan_rekey(root, &old_key, &new_key, dry_run)?;

            if plan.issue_renames.is_empty() {
                crate::rich_text_signals::emit_stderr_line(
                    "Project is already rekeyed to this key",
                );
                return Ok(None);
            }

            if !dry_run {
                crate::rekey::execute_rekey(root, &mut plan)?;
            }
            let mut renames: Vec<(&String, &String)> = plan.issue_renames.iter().collect();
            renames.sort();
            let lines: Vec<String> = renames
                .into_iter()
                .map(|(old_id, new_id)| {
                    if dry_run {
                        let rewrites = plan.text_rewrites.get(old_id).unwrap_or(&0);
                        format!("{old_id} -> {new_id} ({rewrites} rewrites)")
                    } else {
                        format!("Rekeyed {old_id} -> {new_id}")
                    }
                })
                .collect();
            Ok(Some(lines.join("\n")))
        }
        Commands::Setup { command } => match command {
            SetupCommands::Agents { force } => {
                ensure_agents_file(root, force)?;
                Ok(None)
            }
            SetupCommands::Ai {
                key,
                from_stdin,
                variable,
                status,
            } => execute_setup_ai(root, key, from_stdin, variable, status),
            SetupCommands::Env {
                name,
                value,
                from_stdin,
                status,
            } => execute_setup_env(root, name, value, from_stdin, status),
        },
        Commands::Methodology { command } => match command {
            MethodologyCommands::List => {
                let configuration_path = get_configuration_path(root)?;
                let configuration = load_project_configuration(&configuration_path)?;
                let repository_root = configuration_path.parent().unwrap_or(root);
                let listing_lines: Vec<String> = crate::methodology_bundles::list_methodologies(
                    repository_root,
                    &configuration,
                )?
                .iter()
                .map(|listing| {
                    format!(
                        "{} {} ({}) {}",
                        if listing.active { "*" } else { "-" },
                        listing.name,
                        listing.source,
                        listing.title
                    )
                })
                .collect();
                Ok(Some(listing_lines.join("\n")))
            }
            MethodologyCommands::Show { methodology } => {
                let rendered_methodology =
                    crate::agents_management::render_methodology_by_name(root, &methodology)?;
                Ok(Some(rendered_methodology.content))
            }
            MethodologyCommands::Run {
                methodology,
                tool,
                tool_arguments,
            } => {
                let configuration_path = get_configuration_path(root)?;
                let configuration = load_project_configuration(&configuration_path)?;
                let repository_root = configuration_path.parent().unwrap_or(root);
                let tool_standard_output = crate::methodology_bundles::run_methodology_tool(
                    repository_root,
                    &configuration,
                    &methodology,
                    &tool,
                    &tool_arguments,
                )?;
                Ok(Some(tool_standard_output))
            }
        },
        Commands::Create {
            title,
            issue_type,
            priority,
            assignee,
            parent,
            label,
            description,
            local,
            project,
            no_validate,
            focus,
            id,
            agent_platform,
            agent_model,
            agent_name,
            agent_settings,
            no_agent_provenance,
            json,
        } => {
            let title_text = title.join(" ");
            if title_text.trim().is_empty() {
                return Err(KanbusError::IssueOperation("title is required".to_string()));
            }
            let raw_description_text = description
                .as_ref()
                .map(|values| values.join(" "))
                .unwrap_or_default();
            let (quality_result, description_text) = if raw_description_text.is_empty() {
                (None, raw_description_text)
            } else {
                let qr = apply_text_quality_signals(&raw_description_text);
                let repaired = qr.text.clone();
                (Some(qr), repaired)
            };
            if !no_validate && !description_text.is_empty() {
                validate_code_blocks(&description_text)?;
            }
            if focus {
                return Err(deprecated_create_focus_error());
            }
            let agent_metadata = resolve_agent_metadata(&AgentMetadataRequest {
                platform: agent_platform,
                model: agent_model,
                name: agent_name,
                settings_json: agent_settings,
            })?;
            if beads_mode {
                reject_agent_metadata_in_beads_mode(agent_metadata.is_some())?;
            }
            if beads_mode && local {
                return Err(KanbusError::IssueOperation(
                    "beads mode does not support local issues".to_string(),
                ));
            }
            if beads_mode && project.is_some() {
                return Err(KanbusError::IssueOperation(
                    "beads mode does not support --project".to_string(),
                ));
            }
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::Before,
                HookEvent::IssueCreate,
                serde_json::json!({
                    "title": title_text.clone(),
                    "issue_type": issue_type.clone(),
                    "priority": priority,
                    "assignee": assignee.clone(),
                    "parent": parent.clone(),
                    "labels": label.clone(),
                    "description": if description_text.is_empty() { serde_json::Value::Null } else { serde_json::Value::String(description_text.clone()) },
                    "local": local,
                }),
                &[],
                hook_options,
            )?;
            if beads_mode {
                let issue = create_beads_issue(
                    &root_for_beads,
                    &title_text,
                    issue_type.as_deref(),
                    priority,
                    assignee.as_deref(),
                    parent.as_deref(),
                    if description_text.is_empty() {
                        None
                    } else {
                        Some(description_text.as_str())
                    },
                )?;

                let use_color = should_use_color();
                let output = format_issue_for_display(&issue, None, use_color, false, None);
                if let Some(ref qr) = quality_result {
                    emit_signals(qr, "description", Some(&issue.identifier), None, false);
                }
                run_lifecycle_hooks_for_context(
                    root,
                    context,
                    HookPhase::After,
                    HookEvent::IssueCreate,
                    serde_json::json!({
                        "issue": serialize_issue(&issue),
                        "local": local,
                    }),
                    std::slice::from_ref(&issue),
                    hook_options,
                )?;
                return Ok(Some(output));
            }
            let create_context = context.ok_or_else(|| {
                KanbusError::IssueOperation("project not initialized".to_string())
            })?;
            let target_project = resolve_create_project(create_context, project, local)?;
            let request = IssueCreationRequest {
                root: root.to_path_buf(),
                title: title_text,
                issue_type,
                priority,
                assignee,
                parent,
                labels: label,
                description: if description_text.is_empty() {
                    None
                } else {
                    Some(description_text)
                },
                local,
                validate: !no_validate,
                requested_id: id,
                agent: agent_metadata,
                project: target_project,
            };
            let result = create_issue_with_context(&request, create_context)?;
            let configuration = result.configuration;
            let issue = result.issue;

            let use_color = should_use_color();
            let output = if json {
                machine_readable_issue_json(Some(&issue))
            } else {
                format_issue_for_display(&issue, Some(&configuration), use_color, false, None)
            };
            if let Some(ref qr) = quality_result {
                emit_signals(qr, "description", Some(&issue.identifier), None, false);
            }
            emit_agent_provenance_warning(
                &issue.identifier,
                issue.agent.as_ref(),
                None,
                no_agent_provenance,
            );
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::After,
                HookEvent::IssueCreate,
                serde_json::json!({
                    "issue": serialize_issue(&issue),
                    "local": local,
                }),
                std::slice::from_ref(&issue),
                hook_options,
            )?;
            Ok(Some(output))
        }
        Commands::Show {
            identifier,
            json,
            raw,
            project_root,
        } => {
            let lookup_root = project_root.as_deref().unwrap_or(root);
            let lookup_context_owned = match project_root.as_deref() {
                Some(project_root_path) => ProjectContext::discover(project_root_path)?,
                None => None,
            };
            let lookup_context = if project_root.is_some() {
                lookup_context_owned.as_ref()
            } else {
                context
            };
            let beads_root_for_show = beads_root(lookup_root, lookup_context);
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::Before,
                HookEvent::IssueShow,
                serde_json::json!({
                    "identifier": identifier.clone(),
                    "json": json,
                    "project_root": project_root
                        .as_ref()
                        .map(|value| value.display().to_string()),
                }),
                &[],
                hook_options,
            )?;
            let (issue, configuration) = if beads_mode {
                let mut beads_issue = load_beads_issue_by_id(&beads_root_for_show, &identifier)?;
                let (normalized, _) = crate::issue_comment::ensure_comment_ids(&beads_issue);
                beads_issue = normalized;

                if let Ok(project_lookup) =
                    load_issue_from_project_with_context(root, context, &identifier)
                {
                    let project_issue = project_lookup.issue;
                    beads_issue = merge_issue_views(beads_issue, project_issue);
                }

                (beads_issue, None)
            } else {
                match load_issue_from_project_with_context(lookup_root, lookup_context, &identifier)
                {
                    Ok(lookup) => {
                        let lookup_context = lookup_context.ok_or_else(|| {
                            KanbusError::IssueOperation("project not initialized".to_string())
                        })?;
                        let configuration = lookup_context
                            .configuration_for_project_directory(lookup.project_dir.as_path())?
                            .into_owned();
                        let mut issue = crate::issue_comment::ensure_comment_ids(&lookup.issue).0;
                        if configuration.beads_compatibility {
                            if let Ok(beads_issue) =
                                load_beads_issue_by_id(&beads_root_for_show, &identifier)
                            {
                                issue = merge_issue_views(beads_issue, issue);
                            }
                        }
                        (issue, Some(configuration))
                    }
                    Err(KanbusError::IssueOperation(message)) if message == "not found" => {
                        let Some((issue, beads_root)) =
                            load_beads_issue_from_workspace(lookup_root, &identifier)?
                        else {
                            return Err(KanbusError::IssueOperation("not found".to_string()));
                        };
                        let configuration_path = beads_root.join(".kanbus.yml");
                        let configuration = if configuration_path.is_file() {
                            Some(load_project_configuration(&configuration_path)?)
                        } else {
                            None
                        };
                        (issue, configuration)
                    }
                    Err(error) => return Err(error),
                }
            };
            let output = if json {
                machine_readable_issue_json(Some(&issue))
            } else {
                let summary_comment_idx = issue
                    .comments
                    .iter()
                    .rposition(|c| c.comment_type.as_str() == "summary");

                if summary_comment_idx.is_some() {
                    let mut new_issue = issue.clone();
                    crate::summarize::apply_virtualized_issue_view(&mut new_issue, raw);
                    let use_color = should_use_color();
                    let all_issues =
                        load_issues_for_display(beads_mode, lookup_root, lookup_context);
                    format_issue_for_display(
                        &new_issue,
                        configuration.as_ref(),
                        use_color,
                        false,
                        all_issues.as_deref(),
                    )
                } else {
                    let use_color = should_use_color();
                    let all_issues =
                        load_issues_for_display(beads_mode, lookup_root, lookup_context);
                    format_issue_for_display(
                        &issue,
                        configuration.as_ref(),
                        use_color,
                        false,
                        all_issues.as_deref(),
                    )
                }
            };
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::After,
                HookEvent::IssueShow,
                serde_json::json!({
                    "identifier": identifier,
                    "json": json,
                    "issue": serialize_issue(&issue),
                }),
                std::slice::from_ref(&issue),
                hook_options,
            )?;
            Ok(Some(output))
        }
        Commands::Update {
            identifier,
            title,
            description,
            status,
            priority,
            assignee,
            add_labels,
            remove_labels,
            set_labels,
            parent,
            claim,
            no_validate,
            agent_platform,
            agent_model,
            agent_name,
            agent_settings,
            json,
        } => {
            let title_text = title
                .as_ref()
                .map(|values| values.join(" "))
                .unwrap_or_default();
            let description_text = description
                .as_ref()
                .map(|values| values.join(" "))
                .unwrap_or_default();
            let assignee_value = if claim {
                Some(get_current_user())
            } else {
                assignee.clone()
            };
            let title_value = if title_text.is_empty() {
                None
            } else {
                Some(title_text.as_str())
            };
            let description_value = if description_text.is_empty() {
                None
            } else {
                Some(description_text.as_str())
            };
            let (update_quality_result, repaired_description) =
                if let Some(desc) = description_value {
                    let qr = apply_text_quality_signals(desc);
                    let repaired = qr.text.clone();
                    (Some(qr), Some(repaired))
                } else {
                    (None, None)
                };
            let final_description_value = repaired_description.as_deref();
            let agent_metadata = resolve_agent_metadata(&AgentMetadataRequest {
                platform: agent_platform,
                model: agent_model,
                name: agent_name,
                settings_json: agent_settings,
            })?;
            if beads_mode {
                reject_agent_metadata_in_beads_mode(agent_metadata.is_some())?;
            }
            if !no_validate {
                if let Some(text) = final_description_value {
                    validate_code_blocks(text)?;
                }
            }
            let before_issue_for_hooks = if beads_mode {
                load_beads_issue_by_id(&root_for_beads, &identifier).ok()
            } else {
                load_issue_from_project_with_context(root, context, &identifier)
                    .ok()
                    .map(|lookup| lookup.issue)
            };
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::Before,
                HookEvent::IssueUpdate,
                serde_json::json!({
                    "identifier": identifier.clone(),
                    "title": title_value,
                    "description": final_description_value,
                    "status": status.clone(),
                    "priority": priority,
                    "assignee": assignee_value.clone(),
                    "add_labels": add_labels.clone(),
                    "remove_labels": remove_labels.clone(),
                    "set_labels": set_labels.clone(),
                    "parent": parent.clone(),
                    "claim": claim,
                    "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                }),
                &[],
                hook_options,
            )?;
            #[allow(clippy::needless_late_init)]
            let after_issue_for_hooks: Option<IssueData>;
            if beads_mode {
                if parent.is_some() {
                    return Err(KanbusError::IssueOperation(
                        "parent update not supported in beads mode".to_string(),
                    ));
                }
                let before_issue = load_beads_issue_by_id(&root_for_beads, &identifier)?;
                let mut proposed_issue = before_issue.clone();
                if let Some(new_status) = status.as_deref() {
                    proposed_issue.status = new_status.to_string();
                }
                if let Some(new_priority) = priority {
                    proposed_issue.priority = i32::from(new_priority);
                }
                if let Some(new_title) = title_value {
                    proposed_issue.title = new_title.to_string();
                }
                if let Some(new_description) = final_description_value {
                    proposed_issue.description = new_description.to_string();
                }
                if let Some(new_assignee) = assignee_value.as_deref() {
                    proposed_issue.assignee = Some(new_assignee.to_string());
                }
                if set_labels.is_some() || !add_labels.is_empty() || !remove_labels.is_empty() {
                    let mut labels = if let Some(value) = set_labels.as_deref() {
                        value
                            .split(',')
                            .map(|label| label.trim().to_string())
                            .filter(|label| !label.is_empty())
                            .collect::<Vec<_>>()
                    } else {
                        proposed_issue.labels.clone()
                    };
                    for label in &add_labels {
                        let trimmed = label.trim();
                        if !trimmed.is_empty()
                            && !labels
                                .iter()
                                .any(|existing| existing.eq_ignore_ascii_case(trimmed))
                        {
                            labels.push(trimmed.to_string());
                        }
                    }
                    if !remove_labels.is_empty() {
                        labels.retain(|label| {
                            !remove_labels
                                .iter()
                                .any(|to_remove| label.eq_ignore_ascii_case(to_remove.trim()))
                        });
                    }
                    proposed_issue.labels = labels;
                }
                if !no_validate {
                    let mut project_context = None;
                    match get_configuration_path(&root_for_beads) {
                        Ok(config_path) => {
                            let configuration = load_project_configuration(&config_path)?;
                            let project_dir =
                                crate::project::load_project_directory(&root_for_beads)?;
                            project_context = Some((project_dir, configuration));
                        }
                        Err(KanbusError::IssueOperation(message))
                            if message == "project not initialized" => {}
                        Err(error) => return Err(error),
                    }

                    if let Some((_, configuration)) = project_context.as_ref() {
                        if proposed_issue.status != before_issue.status {
                            crate::workflows::validate_status_value(
                                configuration,
                                &proposed_issue.issue_type,
                                &proposed_issue.status,
                                Some(&proposed_issue.identifier),
                            )?;
                            crate::workflows::validate_status_transition(
                                configuration,
                                &proposed_issue.issue_type,
                                &before_issue.status,
                                &proposed_issue.status,
                            )?;
                        }
                    }

                    if let Some((project_dir, configuration)) = project_context.as_ref() {
                        let policies_dir = project_dir.join("policies");
                        if policies_dir.is_dir() {
                            let policy_documents =
                                crate::policy_loader::load_policies(&policies_dir)?;
                            if !policy_documents.is_empty() {
                                let mut all_issues = load_beads_issues(&root_for_beads)?;
                                if let Some(existing_issue) = all_issues
                                    .iter_mut()
                                    .find(|issue| issue.identifier == proposed_issue.identifier)
                                {
                                    *existing_issue = proposed_issue.clone();
                                }
                                let transition = if proposed_issue.status != before_issue.status {
                                    Some(crate::policy_context::StatusTransition {
                                        from: before_issue.status.clone(),
                                        to: proposed_issue.status.clone(),
                                    })
                                } else {
                                    None
                                };
                                let policy_context = crate::policy_context::PolicyContext {
                                    current_issue: Some(before_issue.clone()),
                                    proposed_issue: proposed_issue.clone(),
                                    transition,
                                    operation: crate::policy_context::PolicyOperation::Update,
                                    project_configuration: configuration.clone(),
                                    all_issues,
                                };
                                crate::policy_evaluator::evaluate_policies(
                                    &policy_context,
                                    &policy_documents,
                                )?;
                            }
                        }
                    }
                }
                update_beads_issue(
                    &root_for_beads,
                    &identifier,
                    status.as_deref(),
                    priority,
                    title_value,
                    final_description_value,
                    assignee_value.as_deref(),
                    &add_labels,
                    &remove_labels,
                    set_labels.as_deref(),
                )?;
                after_issue_for_hooks = load_beads_issue_by_id(&root_for_beads, &identifier).ok();
            } else {
                let update_result = update_issue_with_context(
                    root,
                    context,
                    &identifier,
                    title_value,
                    final_description_value,
                    status.as_deref(),
                    assignee_value.as_deref(),
                    priority,
                    claim,
                    !no_validate,
                    &add_labels,
                    &remove_labels,
                    set_labels.as_deref(),
                    parent.as_deref(),
                    None,
                    agent_metadata,
                )?;
                after_issue_for_hooks = Some(update_result.issue.clone());
                let formatted_identifier = format_issue_key(&identifier, false);
                if let Some(ref qr) = update_quality_result {
                    emit_signals(qr, "description", Some(&identifier), None, true);
                }
                let issues_for_policy = after_issue_for_hooks
                    .as_ref()
                    .map(|issue| vec![issue.clone()])
                    .unwrap_or_default();
                run_lifecycle_hooks_for_context(
                    root,
                    context,
                    HookPhase::After,
                    HookEvent::IssueUpdate,
                    serde_json::json!({
                        "identifier": identifier,
                        "status": status,
                        "priority": priority,
                        "assignee": assignee_value,
                        "add_labels": add_labels,
                        "remove_labels": remove_labels,
                        "set_labels": set_labels,
                        "parent": parent,
                        "claim": claim,
                        "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                        "after_issue": after_issue_for_hooks.as_ref().map(serialize_issue),
                    }),
                    &issues_for_policy,
                    hook_options,
                )?;
                if json {
                    return Ok(Some(machine_readable_issue_json(
                        after_issue_for_hooks.as_ref(),
                    )));
                }
                let message = if update_result.changed {
                    format!("Updated {}", formatted_identifier)
                } else {
                    format!("No changes for {}", formatted_identifier)
                };
                return Ok(Some(message));
            }
            let formatted_identifier = format_issue_key(&identifier, false);
            if let Some(ref qr) = update_quality_result {
                emit_signals(qr, "description", Some(&identifier), None, true);
            }
            let issues_for_policy = after_issue_for_hooks
                .as_ref()
                .map(|issue| vec![issue.clone()])
                .unwrap_or_default();
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::After,
                HookEvent::IssueUpdate,
                serde_json::json!({
                    "identifier": identifier,
                    "status": status,
                    "priority": priority,
                    "assignee": assignee_value,
                    "add_labels": add_labels,
                    "remove_labels": remove_labels,
                    "set_labels": set_labels,
                    "parent": parent,
                    "claim": claim,
                    "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                    "after_issue": after_issue_for_hooks.as_ref().map(serialize_issue),
                }),
                &issues_for_policy,
                hook_options,
            )?;
            if json {
                return Ok(Some(machine_readable_issue_json(
                    after_issue_for_hooks.as_ref(),
                )));
            }
            Ok(Some(format!("Updated {}", formatted_identifier)))
        }
        Commands::Move {
            identifier,
            issue_type,
            status,
            no_validate,
        } => {
            if beads_mode {
                return Err(KanbusError::IssueOperation(
                    "move is not supported in beads mode".to_string(),
                ));
            }
            let before_issue_for_hooks = load_issue_from_project(root, &identifier)
                .ok()
                .map(|lookup| lookup.issue);
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::Before,
                HookEvent::IssueUpdate,
                serde_json::json!({
                    "identifier": identifier.clone(),
                    "issue_type": issue_type.clone(),
                    "status": status.clone(),
                    "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                }),
                &[],
                hook_options,
            )?;
            let update_result = update_issue(
                root,
                &identifier,
                None,
                None,
                status.as_deref(),
                None,
                None,
                false,
                !no_validate,
                &[],
                &[],
                None,
                None,
                Some(&issue_type),
                None,
            )?;
            let moved_issue = update_result.issue;
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::After,
                HookEvent::IssueUpdate,
                serde_json::json!({
                    "identifier": identifier.clone(),
                    "issue_type": issue_type.clone(),
                    "status": status.clone(),
                    "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                    "after_issue": serialize_issue(&moved_issue),
                }),
                std::slice::from_ref(&moved_issue),
                hook_options,
            )?;
            let formatted_identifier = format_issue_key(&identifier, false);
            Ok(Some(format!(
                "Moved {} to type {}",
                formatted_identifier, moved_issue.issue_type
            )))
        }
        Commands::Bulk { command } => match command {
            BulkCommands::Update {
                ids,
                where_type,
                where_status,
                set_status,
                set_assignee,
                no_validate,
            } => {
                if beads_mode {
                    return Err(KanbusError::IssueOperation(
                        "bulk update is not supported in beads mode".to_string(),
                    ));
                }
                if ids.is_empty() && where_type.is_none() && where_status.is_none() {
                    return Err(KanbusError::IssueOperation(
                        "bulk update requires at least one selector (--id, --where-type, or --where-status)".to_string(),
                    ));
                }
                if set_status.is_none() && set_assignee.is_none() {
                    return Err(KanbusError::IssueOperation(
                        "bulk update requires at least one setter (--set-status or --set-assignee)"
                            .to_string(),
                    ));
                }
                run_lifecycle_hooks_for_context(
                    root,
                    context,
                    HookPhase::Before,
                    HookEvent::IssueUpdate,
                    serde_json::json!({
                        "ids": ids.clone(),
                        "where_type": where_type.clone(),
                        "where_status": where_status.clone(),
                        "set_status": set_status.clone(),
                        "set_assignee": set_assignee.clone(),
                    }),
                    &[],
                    hook_options,
                )?;

                let mut selected = Vec::new();
                let mut seen = HashSet::new();

                for identifier in &ids {
                    let update_result = update_issue(
                        root,
                        identifier,
                        None,
                        None,
                        set_status.as_deref(),
                        set_assignee.as_deref(),
                        None,
                        false,
                        !no_validate,
                        &[],
                        &[],
                        None,
                        None,
                        None,
                        None,
                    )?;
                    if update_result.changed && seen.insert(update_result.issue.identifier.clone())
                    {
                        selected.push(update_result.issue);
                    }
                }

                if where_type.is_some() || where_status.is_some() {
                    let filtered = list_issues(
                        root,
                        where_status.as_deref(),
                        where_type.as_deref(),
                        None,
                        None,
                        None,
                        None,
                        None,
                        &[],
                        true,
                        false,
                    )?;
                    for issue in filtered {
                        if seen.contains(&issue.identifier) {
                            continue;
                        }
                        let update_result = update_issue(
                            root,
                            &issue.identifier,
                            None,
                            None,
                            set_status.as_deref(),
                            set_assignee.as_deref(),
                            None,
                            false,
                            !no_validate,
                            &[],
                            &[],
                            None,
                            None,
                            None,
                            None,
                        )?;
                        if update_result.changed {
                            seen.insert(update_result.issue.identifier.clone());
                            selected.push(update_result.issue);
                        }
                    }
                }

                run_lifecycle_hooks_for_context(
                    root,
                    context,
                    HookPhase::After,
                    HookEvent::IssueUpdate,
                    serde_json::json!({
                        "ids": ids,
                        "where_type": where_type,
                        "where_status": where_status,
                        "set_status": set_status,
                        "set_assignee": set_assignee,
                        "updated_issue_ids": selected.iter().map(|issue| issue.identifier.clone()).collect::<Vec<_>>(),
                    }),
                    &selected,
                    hook_options,
                )?;
                Ok(Some(format!("Updated {} issue(s)", selected.len())))
            }
        },
        Commands::Close {
            identifier,
            comment,
            json,
        } => {
            if let Some(comment_text) = comment {
                if comment_text.trim().is_empty() {
                    return Err(KanbusError::IssueOperation(
                        "comment text is required".to_string(),
                    ));
                }
                let comment_quality_result = apply_text_quality_signals(&comment_text);
                let repaired_comment_text = comment_quality_result.text.clone();
                validate_code_blocks(&repaired_comment_text)?;
                let before_comment_issue_for_hooks = if beads_mode {
                    load_beads_issue_by_id(&root_for_beads, &identifier).ok()
                } else {
                    load_issue_from_project(root, &identifier)
                        .ok()
                        .map(|lookup| lookup.issue)
                };
                run_lifecycle_hooks_for_context(
                    root,
                    context,
                    HookPhase::Before,
                    HookEvent::IssueComment,
                    serde_json::json!({
                        "identifier": identifier.clone(),
                        "text": repaired_comment_text.clone(),
                        "before_issue": before_comment_issue_for_hooks.as_ref().map(serialize_issue),
                    }),
                    &[],
                    hook_options,
                )?;
                let after_comment_issue_for_hooks: Option<IssueData> = if beads_mode {
                    add_beads_comment(
                        &root_for_beads,
                        &identifier,
                        &get_current_user(),
                        &repaired_comment_text,
                    )?;
                    emit_signals(
                        &comment_quality_result,
                        "comment",
                        Some(&identifier),
                        None,
                        false,
                    );
                    load_beads_issue_by_id(&root_for_beads, &identifier).ok()
                } else {
                    let comment_result = add_comment(
                        root,
                        &identifier,
                        &get_current_user(),
                        &repaired_comment_text,
                        None,
                    )?;
                    emit_signals(
                        &comment_quality_result,
                        "comment",
                        Some(&identifier),
                        comment_result.comment.id.as_deref(),
                        false,
                    );
                    Some(comment_result.issue)
                };
                run_lifecycle_hooks_for_context(
                    root,
                    context,
                    HookPhase::After,
                    HookEvent::IssueComment,
                    serde_json::json!({
                        "identifier": identifier.clone(),
                        "text": repaired_comment_text,
                        "before_issue": before_comment_issue_for_hooks.as_ref().map(serialize_issue),
                        "after_issue": after_comment_issue_for_hooks.as_ref().map(serialize_issue),
                    }),
                    &[],
                    hook_options,
                )?;
            }
            let before_issue_for_hooks = if beads_mode {
                load_beads_issue_by_id(&root_for_beads, &identifier).ok()
            } else {
                load_issue_from_project(root, &identifier)
                    .ok()
                    .map(|lookup| lookup.issue)
            };
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::Before,
                HookEvent::IssueClose,
                serde_json::json!({
                    "identifier": identifier.clone(),
                    "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                }),
                &[],
                hook_options,
            )?;
            let after_issue_for_hooks: Option<IssueData> = if beads_mode {
                update_beads_issue(
                    &root_for_beads,
                    &identifier,
                    Some("closed"),
                    None,
                    None,
                    None,
                    None,
                    &[],
                    &[],
                    None,
                )?;
                load_beads_issue_by_id(&root_for_beads, &identifier).ok()
            } else {
                let closed_issue = close_issue(root, &identifier)?;
                Some(closed_issue)
            };
            let formatted_identifier = format_issue_key(&identifier, false);
            let issues_for_policy = after_issue_for_hooks
                .as_ref()
                .map(|issue| vec![issue.clone()])
                .unwrap_or_default();
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::After,
                HookEvent::IssueClose,
                serde_json::json!({
                    "identifier": identifier,
                    "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                    "after_issue": after_issue_for_hooks.as_ref().map(serialize_issue),
                }),
                &issues_for_policy,
                hook_options,
            )?;
            if json {
                return Ok(Some(machine_readable_issue_json(
                    after_issue_for_hooks.as_ref(),
                )));
            }
            Ok(Some(format!("Closed {}", formatted_identifier)))
        }
        Commands::Commit => {
            let result = commit_project_issues(root)?;
            if result.committed {
                Ok(Some(
                    if result.includes_events {
                        "Committed project/issues and project/events"
                    } else {
                        "Committed project/issues"
                    }
                    .to_string(),
                ))
            } else {
                Ok(Some("Nothing to commit".to_string()))
            }
        }
        Commands::Sync { dry_run, no_push } => Ok(Some(sync_board(
            root,
            SyncOptions {
                dry_run,
                skip_push: no_push,
            },
        )?)),
        Commands::Resolve {
            paths,
            configure_driver,
        } => {
            if configure_driver {
                configure_merge_driver(root, "kbs")?;
                return Ok(Some(
                    "Configured the Kanbus merge driver for this clone".to_string(),
                ));
            }
            let report = resolve_conflicted_issue_files(root, &paths)?;
            Ok(Some(format_resolve_report(&report)))
        }
        Commands::MergeDriver { base, ours, theirs } => {
            run_merge_driver(root, &base, &ours, &theirs)?;
            Ok(None)
        }
        Commands::Delete {
            identifier,
            yes: yes_flag,
            recursive,
        } => {
            let issue_for_hooks = if beads_mode {
                load_beads_issue_by_id(&root_for_beads, &identifier).ok()
            } else {
                load_issue_from_project(root, &identifier)
                    .ok()
                    .map(|lookup| lookup.issue)
            };
            if beads_mode {
                if !yes_flag {
                    if !delete_terminal_is_interactive() {
                        return Err(KanbusError::IssueOperation(
                            "delete requires confirmation (re-run with --yes)".to_string(),
                        ));
                    }
                    eprint!("Delete \"{}\" and its event history? [y/N] ", identifier);
                    use std::io::Write;
                    std::io::stderr().flush().ok();
                    let mut input = String::new();
                    std::io::stdin().read_line(&mut input).ok();
                    let reply = input.trim().to_ascii_lowercase();
                    if reply != "y" && reply != "yes" {
                        return Ok(Some("Delete cancelled.".to_string()));
                    }
                }
                let mut beads_recursive = recursive;
                if recursive && !yes_flag {
                    let beads_descendants = crate::beads_write::get_beads_descendant_identifiers(
                        &root_for_beads,
                        &identifier,
                    )?;
                    if !beads_descendants.is_empty() {
                        let formatted: String = if beads_descendants.len() > 5 {
                            format!(
                                "{} and {} more",
                                beads_descendants[..5].join(", "),
                                beads_descendants.len() - 5
                            )
                        } else {
                            beads_descendants.join(", ")
                        };
                        eprint!(
                            "Also delete {} descendant(s): {}? [y/N] ",
                            beads_descendants.len(),
                            formatted
                        );
                        std::io::stderr().flush().ok();
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).ok();
                        let reply = input.trim().to_ascii_lowercase();
                        if reply != "y" && reply != "yes" {
                            beads_recursive = false;
                        }
                    }
                }
                run_lifecycle_hooks_for_context(
                    root,
                    context,
                    HookPhase::Before,
                    HookEvent::IssueDelete,
                    serde_json::json!({
                        "identifier": identifier.clone(),
                        "recursive": beads_recursive,
                        "before_issue": issue_for_hooks.as_ref().map(serialize_issue),
                    }),
                    &[],
                    hook_options,
                )?;
                delete_beads_issue(&root_for_beads, &identifier, beads_recursive)?;
                let formatted_identifier = format_issue_key(&identifier, false);
                run_lifecycle_hooks_for_context(
                    root,
                    context,
                    HookPhase::After,
                    HookEvent::IssueDelete,
                    serde_json::json!({
                        "identifier": identifier.clone(),
                        "recursive": beads_recursive,
                        "deleted_issue_ids": vec![identifier],
                        "before_issue": issue_for_hooks.as_ref().map(serialize_issue),
                    }),
                    &[],
                    hook_options,
                )?;
                return Ok(Some(format!("Deleted {}", formatted_identifier)));
            }
            if !yes_flag {
                if !delete_terminal_is_interactive() {
                    return Err(KanbusError::IssueOperation(
                        "delete requires confirmation (re-run with --yes)".to_string(),
                    ));
                }
                eprint!("Delete \"{}\" and its event history? [y/N] ", identifier);
                use std::io::Write;
                std::io::stderr().flush().ok();
                let mut input = String::new();
                std::io::stdin().read_line(&mut input).ok();
                let reply = input.trim().to_ascii_lowercase();
                if reply != "y" && reply != "yes" {
                    return Ok(Some("Delete cancelled.".to_string()));
                }
            }
            let lookup = load_issue_from_project(root, &identifier)?;
            let mut descendants = if recursive {
                crate::issue_delete::get_descendant_identifiers(&lookup.project_dir, &identifier)?
            } else {
                vec![]
            };
            if !descendants.is_empty() && !yes_flag && delete_terminal_is_interactive() {
                let formatted: String = if descendants.len() > 5 {
                    format!(
                        "{} and {} more",
                        descendants[..5].join(", "),
                        descendants.len() - 5
                    )
                } else {
                    descendants.join(", ")
                };
                eprint!(
                    "Also delete {} descendant(s): {}? [y/N] ",
                    descendants.len(),
                    formatted
                );
                std::io::stderr().flush().ok();
                let mut input = String::new();
                std::io::stdin().read_line(&mut input).ok();
                let reply = input.trim().to_ascii_lowercase();
                if reply != "y" && reply != "yes" {
                    descendants.clear();
                }
            }
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::Before,
                HookEvent::IssueDelete,
                serde_json::json!({
                    "identifier": identifier.clone(),
                    "recursive": recursive,
                    "candidate_descendants": descendants.clone(),
                    "before_issue": issue_for_hooks.as_ref().map(serialize_issue),
                }),
                &[],
                hook_options,
            )?;
            descendants.push(identifier.clone());
            let retain_audit_event = !recursive;
            let mut deleted_lines = Vec::new();
            for issue_id in &descendants {
                delete_issue(root, issue_id, retain_audit_event)?;
                let formatted_identifier = format_issue_key(issue_id, false);
                deleted_lines.push(format!("Deleted {}", formatted_identifier));
            }
            let issues_for_policy = issue_for_hooks
                .as_ref()
                .map(|issue| vec![issue.clone()])
                .unwrap_or_default();
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::After,
                HookEvent::IssueDelete,
                serde_json::json!({
                    "identifier": identifier,
                    "recursive": recursive,
                    "deleted_issue_ids": descendants,
                    "before_issue": issue_for_hooks.as_ref().map(serialize_issue),
                }),
                &issues_for_policy,
                hook_options,
            )?;
            Ok(Some(deleted_lines.join("\n")))
        }
        Commands::Comment {
            command,
            identifier,
            text,
            no_validate,
            body_file,
            agent_platform,
            agent_model,
            agent_name,
            agent_settings,
            no_agent_provenance,
            json,
        } => match command {
            Some(CommentCommands::Update {
                identifier,
                comment_id,
                text,
                agent_platform: update_agent_platform,
                agent_model: update_agent_model,
                agent_name: update_agent_name,
                agent_settings: update_agent_settings,
            }) => {
                let text_value = text.join(" ");
                let has_text = !text_value.trim().is_empty();
                let agent_metadata = resolve_agent_metadata(&AgentMetadataRequest {
                    platform: update_agent_platform,
                    model: update_agent_model,
                    name: update_agent_name,
                    settings_json: update_agent_settings,
                })?;
                if beads_mode {
                    reject_agent_metadata_in_beads_mode(agent_metadata.is_some())?;
                }
                if !has_text && agent_metadata.is_none() {
                    return Err(KanbusError::IssueOperation(
                        "comment text is required".to_string(),
                    ));
                }
                let comment_update_quality_result = if has_text {
                    Some(apply_text_quality_signals(&text_value))
                } else {
                    None
                };
                let repaired_text_value = comment_update_quality_result
                    .as_ref()
                    .map(|result| result.text.clone());
                if !no_validate {
                    if let Some(text) = repaired_text_value.as_deref() {
                        validate_code_blocks(text)?;
                    }
                }
                if beads_mode {
                    let Some(text) = repaired_text_value.as_deref() else {
                        return Err(KanbusError::IssueOperation(
                            "comment text is required".to_string(),
                        ));
                    };
                    update_beads_comment(&root_for_beads, &identifier, &comment_id, text)?;
                } else {
                    update_comment(
                        root,
                        &identifier,
                        &comment_id,
                        repaired_text_value.as_deref(),
                        agent_metadata,
                    )?;
                }
                if let Some(quality_result) = comment_update_quality_result.as_ref() {
                    emit_signals(
                        quality_result,
                        "comment",
                        Some(&identifier),
                        Some(&comment_id),
                        true,
                    );
                }
                Ok(None)
            }
            Some(CommentCommands::Delete {
                identifier,
                comment_id,
            }) => {
                if beads_mode {
                    delete_beads_comment(&root_for_beads, &identifier, &comment_id)?;
                } else {
                    delete_comment(root, &identifier, &comment_id)?;
                }
                Ok(None)
            }
            Some(CommentCommands::EnsureIds { identifier }) => {
                if beads_mode {
                    return Err(KanbusError::IssueOperation(
                        "beads mode does not support ensure-ids".to_string(),
                    ));
                }
                ensure_issue_comment_ids(root, &identifier)?;
                Ok(None)
            }
            None => {
                let Some(identifier) = identifier else {
                    return Err(KanbusError::IssueOperation(
                        "issue identifier is required".to_string(),
                    ));
                };
                let text_value = if let Some(path) = body_file.as_deref() {
                    if path == "-" {
                        use std::io::{stdin, Read};
                        let mut buffer = String::new();
                        stdin().read_to_string(&mut buffer).map_err(|error| {
                            KanbusError::Io(format!("failed to read stdin: {error}"))
                        })?;
                        buffer
                    } else {
                        std::fs::read_to_string(path).map_err(|error| {
                            KanbusError::Io(format!("failed to read body file: {error}"))
                        })?
                    }
                } else {
                    text.join(" ")
                };
                if text_value.trim().is_empty() {
                    return Err(KanbusError::IssueOperation(
                        "comment text is required".to_string(),
                    ));
                }
                let add_comment_quality_result = apply_text_quality_signals(&text_value);
                let repaired_comment_text = add_comment_quality_result.text.clone();
                if !no_validate {
                    validate_code_blocks(&repaired_comment_text)?;
                }
                let agent_metadata = resolve_agent_metadata(&AgentMetadataRequest {
                    platform: agent_platform.clone(),
                    model: agent_model.clone(),
                    name: agent_name.clone(),
                    settings_json: agent_settings.clone(),
                })?;
                if beads_mode {
                    reject_agent_metadata_in_beads_mode(agent_metadata.is_some())?;
                }
                let before_issue_for_hooks = if beads_mode {
                    load_beads_issue_by_id(&root_for_beads, &identifier).ok()
                } else {
                    load_issue_from_project(root, &identifier)
                        .ok()
                        .map(|lookup| lookup.issue)
                };
                run_lifecycle_hooks_for_context(
                    root,
                    context,
                    HookPhase::Before,
                    HookEvent::IssueComment,
                    serde_json::json!({
                        "identifier": identifier.clone(),
                        "text": repaired_comment_text.clone(),
                        "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                    }),
                    &[],
                    hook_options,
                )?;
                let after_issue_for_hooks: Option<IssueData> = if beads_mode {
                    add_beads_comment(
                        &root_for_beads,
                        &identifier,
                        &get_current_user(),
                        &repaired_comment_text,
                    )?;
                    emit_signals(
                        &add_comment_quality_result,
                        "comment",
                        Some(&identifier),
                        None,
                        false,
                    );
                    load_beads_issue_by_id(&root_for_beads, &identifier).ok()
                } else {
                    let comment_result = add_comment(
                        root,
                        &identifier,
                        &get_current_user(),
                        &repaired_comment_text,
                        agent_metadata,
                    )?;
                    emit_signals(
                        &add_comment_quality_result,
                        "comment",
                        Some(&identifier),
                        comment_result.comment.id.as_deref(),
                        false,
                    );
                    emit_agent_provenance_warning(
                        &identifier,
                        comment_result.comment.agent.as_ref(),
                        comment_result.comment.id.as_deref(),
                        no_agent_provenance,
                    );
                    let agent_stdout = comment_result
                        .comment
                        .agent
                        .as_ref()
                        .map(|agent| format!("Agent: {}", format_agent_display_line(agent)));
                    run_lifecycle_hooks_for_context(
                        root,
                        context,
                        HookPhase::After,
                        HookEvent::IssueComment,
                        serde_json::json!({
                            "identifier": identifier,
                            "text": repaired_comment_text,
                            "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                            "after_issue": comment_result.issue.clone(),
                        }),
                        &[],
                        hook_options,
                    )?;
                    if json {
                        return Ok(Some(
                            serde_json::to_string_pretty(&comment_result.comment)
                                .expect("failed to serialize comment"),
                        ));
                    }
                    return Ok(agent_stdout);
                };
                run_lifecycle_hooks_for_context(
                    root,
                    context,
                    HookPhase::After,
                    HookEvent::IssueComment,
                    serde_json::json!({
                        "identifier": identifier,
                        "text": repaired_comment_text,
                        "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                        "after_issue": after_issue_for_hooks.as_ref().map(serialize_issue),
                    }),
                    &[],
                    hook_options,
                )?;
                Ok(None)
            }
        },
        Commands::Promote { identifier } => {
            let before_issue_for_hooks = load_issue_from_project(root, &identifier)
                .ok()
                .map(|lookup| lookup.issue);
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::Before,
                HookEvent::IssuePromote,
                serde_json::json!({
                    "identifier": identifier.clone(),
                    "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                }),
                &[],
                hook_options,
            )?;
            let issue = promote_issue(root, &identifier)?;
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::After,
                HookEvent::IssuePromote,
                serde_json::json!({
                    "identifier": identifier,
                    "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                    "after_issue": serialize_issue(&issue),
                }),
                &[],
                hook_options,
            )?;
            Ok(None)
        }
        Commands::Localize { identifier } => {
            let before_issue_for_hooks = load_issue_from_project(root, &identifier)
                .ok()
                .map(|lookup| lookup.issue);
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::Before,
                HookEvent::IssueLocalize,
                serde_json::json!({
                    "identifier": identifier.clone(),
                    "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                }),
                &[],
                hook_options,
            )?;
            let issue = localize_issue(root, &identifier)?;
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::After,
                HookEvent::IssueLocalize,
                serde_json::json!({
                    "identifier": identifier,
                    "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                    "after_issue": serialize_issue(&issue),
                }),
                &[],
                hook_options,
            )?;
            Ok(None)
        }
        Commands::List {
            status,
            issue_type,
            assignee,
            label,
            parent,
            sort,
            search,
            project,
            no_local,
            local_only,
            limit,
            all,
            porcelain,
            full_ids,
            json,
        } => {
            if all && limit.is_some() {
                return Err(KanbusError::IssueOperation(
                    "cannot combine --all with --limit".to_string(),
                ));
            }
            let effective_limit = if all { 0 } else { limit.unwrap_or(0) };
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::Before,
                HookEvent::IssueList,
                serde_json::json!({
                    "status": status.clone(),
                    "issue_type": issue_type.clone(),
                    "assignee": assignee.clone(),
                    "label": label.clone(),
                    "parent": parent.clone(),
                    "sort": sort.clone(),
                    "search": search.clone(),
                    "projects": project.clone(),
                    "no_local": no_local,
                    "local_only": local_only,
                    "limit": effective_limit,
                    "porcelain": porcelain,
                }),
                &[],
                hook_options,
            )?;
            let mut issues = if beads_mode {
                if local_only || no_local {
                    return Err(KanbusError::IssueOperation(
                        "beads mode does not support local filtering".to_string(),
                    ));
                }
                let issues = load_beads_issues(&root_for_beads)?;
                let filtered = filter_issues(
                    issues,
                    status.as_deref(),
                    issue_type.as_deref(),
                    assignee.as_deref(),
                    label.as_deref(),
                    parent.as_deref(),
                );
                let mut searched = search_issues(filtered, search.as_deref());
                // Beads fixtures include closed issues; align with Kanbus list default by hiding
                // closed unless an explicit status filter is provided.
                if status.is_none() {
                    searched.retain(|issue| !issue.status.eq_ignore_ascii_case("closed"));
                }
                searched.sort_by(|a, b| {
                    a.priority
                        .cmp(&b.priority)
                        .then_with(|| sort_timestamp(b).total_cmp(&sort_timestamp(a)))
                        .then(a.identifier.cmp(&b.identifier))
                });
                searched
            } else {
                list_issues_with_context(
                    root,
                    context,
                    status.as_deref(),
                    issue_type.as_deref(),
                    assignee.as_deref(),
                    label.as_deref(),
                    parent.as_deref(),
                    sort.as_deref(),
                    search.as_deref(),
                    &project,
                    !no_local,
                    local_only,
                )?
            };
            if effective_limit > 0 {
                issues.truncate(effective_limit);
            }
            let configuration = if beads_mode {
                None
            } else {
                context.map(|context| &context.configuration)
            };
            let project_context = if beads_mode || full_ids {
                false
            } else {
                !issues
                    .iter()
                    .any(|issue| issue.custom.contains_key("project_path"))
            };
            let listed_identifiers: Vec<String> = issues
                .iter()
                .map(|issue| issue.identifier.clone())
                .collect();
            let mut lines = crate::ids::with_unambiguous_display_ids(&listed_identifiers, || {
                let widths = if porcelain {
                    None
                } else {
                    Some(compute_widths(&issues, project_context))
                };
                issues
                    .iter()
                    .map(|issue| {
                        format_issue_line(
                            issue,
                            widths.as_ref(),
                            porcelain,
                            project_context,
                            configuration,
                            None,
                        )
                    })
                    .collect::<Vec<_>>()
            });
            if !porcelain {
                if let Some(configuration) = configuration {
                    lines.extend(format_empty_status_lines(
                        &issues,
                        configuration,
                        issue_type.as_deref(),
                    ));
                }
            }
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::After,
                HookEvent::IssueList,
                serde_json::json!({
                    "status": status,
                    "issue_type": issue_type,
                    "assignee": assignee,
                    "label": label,
                    "sort": sort,
                    "search": search,
                    "projects": project,
                    "no_local": no_local,
                    "local_only": local_only,
                    "issue_ids": issues.iter().map(|issue| issue.identifier.clone()).collect::<Vec<_>>(),
                }),
                &issues,
                hook_options,
            )?;
            if json {
                let cleaned: Vec<IssueData> =
                    issues.iter().map(without_runtime_annotations).collect();
                return Ok(Some(
                    serde_json::to_string_pretty(&cleaned).expect("failed to serialize issues"),
                ));
            }
            Ok(Some(lines.join("\n")))
        }
        Commands::Validate { json } => match validate_project(root) {
            Ok(()) if json => Ok(Some(r#"{"valid": true, "errors": []}"#.to_string())),
            Ok(()) => Ok(None),
            Err(error) if json => Err(KanbusError::CommandFailureWithOutput {
                exit_code: 1,
                stdout: format!(
                    "{{\"valid\": false, \"errors\": [{}]}}\n",
                    serde_json::to_string(&error.to_string()).unwrap_or_default()
                ),
                stderr: String::new(),
            }),
            Err(error) => Err(error),
        },
        Commands::Stats => {
            let stats = collect_project_stats(root)?;
            let mut lines = Vec::new();
            lines.push(format!("total issues: {}", stats.total));
            lines.push(format!("open issues: {}", stats.open_count));
            lines.push(format!("closed issues: {}", stats.closed_count));
            for (issue_type, count) in stats.type_counts {
                lines.push(format!("type: {issue_type}: {count}"));
            }
            Ok(Some(lines.join("\n")))
        }
        Commands::Dep { args } => {
            if args.is_empty() {
                return Err(KanbusError::IssueOperation(DEP_USAGE.to_string()));
            }

            if args[0] == "tree" {
                if args.len() < 2 {
                    return Err(KanbusError::IssueOperation(
                        "tree requires an identifier".to_string(),
                    ));
                }
                let identifier = args[1].clone();
                let mut depth: Option<usize> = None;
                let mut format = "text".to_string();
                let mut index = 2;
                while index < args.len() {
                    match args[index].as_str() {
                        "--depth" if index + 1 < args.len() => {
                            if let Ok(value) = args[index + 1].parse::<usize>() {
                                depth = Some(value);
                            } else {
                                return Err(KanbusError::IssueOperation(
                                    "depth must be a number".to_string(),
                                ));
                            }
                            index += 2;
                        }
                        "--format" if index + 1 < args.len() => {
                            format = args[index + 1].clone();
                            index += 2;
                        }
                        _ => {
                            index += 1;
                        }
                    }
                }
                let tree = build_dependency_tree(root, &identifier, depth)?;
                let output = render_dependency_tree(&tree, &format, None)?;
                return Ok(Some(output));
            }

            if args.len() < 2 {
                return Err(KanbusError::IssueOperation(DEP_USAGE.to_string()));
            }

            let identifier = &args[0];
            let mut is_remove = false;
            let (dependency_type, target) = if args.get(1).map(String::as_str) == Some("remove") {
                is_remove = true;
                if args.len() < 4 {
                    return Err(KanbusError::IssueOperation(
                        "dependency target is required".to_string(),
                    ));
                }
                (args[2].clone(), args[3].clone())
            } else {
                if args.len() < 3 {
                    return Err(KanbusError::IssueOperation(
                        "dependency target is required".to_string(),
                    ));
                }
                (args[1].clone(), args[2].clone())
            };

            let before_issue_for_hooks = if beads_mode {
                load_beads_issue_by_id(&root_for_beads, identifier).ok()
            } else {
                load_issue_from_project(root, identifier)
                    .ok()
                    .map(|lookup| lookup.issue)
            };
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::Before,
                HookEvent::IssueDependency,
                serde_json::json!({
                    "identifier": identifier,
                    "dependency_type": dependency_type.clone(),
                    "target": target.clone(),
                    "remove": is_remove,
                    "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                }),
                &[],
                hook_options,
            )?;
            let after_issue_for_hooks: Option<IssueData> = if beads_mode {
                if is_remove {
                    remove_beads_dependency(
                        &root_for_beads,
                        identifier,
                        &target,
                        &dependency_type,
                    )?;
                } else {
                    add_beads_dependency(&root_for_beads, identifier, &target, &dependency_type)?;
                }
                load_beads_issue_by_id(&root_for_beads, identifier).ok()
            } else if is_remove {
                Some(remove_dependency(
                    root,
                    identifier,
                    &target,
                    &dependency_type,
                )?)
            } else {
                Some(add_dependency(root, identifier, &target, &dependency_type)?)
            };
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::After,
                HookEvent::IssueDependency,
                serde_json::json!({
                    "identifier": identifier,
                    "dependency_type": dependency_type,
                    "target": target,
                    "remove": is_remove,
                    "before_issue": before_issue_for_hooks.as_ref().map(serialize_issue),
                    "after_issue": after_issue_for_hooks.as_ref().map(serialize_issue),
                }),
                &[],
                hook_options,
            )?;
            Ok(None)
        }
        Commands::Ready {
            no_local,
            local_only,
        } => {
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::Before,
                HookEvent::IssueReady,
                serde_json::json!({
                    "no_local": no_local,
                    "local_only": local_only,
                }),
                &[],
                hook_options,
            )?;
            let issues: Vec<IssueData> = if beads_mode {
                if local_only || no_local {
                    return Err(KanbusError::IssueOperation(
                        "beads mode does not support local filtering".to_string(),
                    ));
                }
                load_beads_issues(&root_for_beads)?
                    .into_iter()
                    .filter(|issue| issue.status != "closed" && !is_issue_blocked(issue))
                    .collect()
            } else {
                list_ready_issues(root, !no_local, local_only)?
            };
            let mut lines = Vec::new();
            for issue in &issues {
                lines.push(format_ready_line(issue));
            }
            run_lifecycle_hooks_for_context(
                root,
                context,
                HookPhase::After,
                HookEvent::IssueReady,
                serde_json::json!({
                    "no_local": no_local,
                    "local_only": local_only,
                    "issue_ids": issues.iter().map(|issue| issue.identifier.clone()).collect::<Vec<_>>(),
                }),
                &issues,
                hook_options,
            )?;
            Ok(Some(lines.join("\n")))
        }
        Commands::RightNow {
            limit,
            all,
            list,
            no_recursive,
            expanded,
            collapsed,
            raw,
            yaml,
            json,
            text,
            status,
            purge,
            issue_ids,
        } => {
            let output_format = resolve_right_now_output_format(yaml, json, text)?;
            let options = RightNowCommandOptions {
                limit,
                tree: !list,
                expanded,
                collapsed,
                raw,
                output_format,
                show_all: all,
                recursive: !no_recursive,
                issue_ids,
                status,
                purge,
            };
            let output = run_right_now_command(root, &options)?;
            Ok(Some(output))
        }
        Commands::Standup {
            profile,
            window,
            lookback,
            skip_weekends,
            no_skip_weekends,
            json,
            no_recursive,
            rollup,
            issue_ids,
        } => {
            if skip_weekends && no_skip_weekends {
                return Err(KanbusError::IssueOperation(
                    "cannot use both --skip-weekends and --no-skip-weekends".to_string(),
                ));
            }
            let skip_weekends_override = if skip_weekends {
                Some(true)
            } else if no_skip_weekends {
                Some(false)
            } else {
                None
            };
            let options = StandupCommandOptions {
                issue_ids,
                profile,
                as_json: json,
                recursive: !no_recursive,
                window,
                lookback,
                skip_weekends: skip_weekends_override,
                rollup,
            };
            let output = run_standup_command(root, &options)?;
            Ok(Some(output))
        }
        Commands::Jira { command } => match command {
            JiraCommands::Pull { dry_run } => {
                let config_path = get_configuration_path(root)?;
                let jira_configuration = load_project_configuration(&config_path)?;
                let jira_config = jira_configuration.jira.as_ref().ok_or_else(|| {
                    KanbusError::Configuration("no jira configuration in .kanbus.yml".to_string())
                })?;
                if !["pull", "both"].contains(&jira_config.sync_direction.as_str()) {
                    return Err(KanbusError::Configuration(
                        "sync_direction must be 'pull' or 'both' to use jira pull".to_string(),
                    ));
                }
                if dry_run {
                    println!("Dry run — no files will be written.\n");
                }
                let result =
                    pull_from_jira(root, jira_config, &jira_configuration.project_key, dry_run)?;
                Ok(Some(format!(
                    "pulled {} new, updated {} existing",
                    result.pulled, result.updated
                )))
            }
        },
        Commands::Snyk { command } => match command {
            SnykCommands::Pull {
                dry_run,
                min_severity,
                org_id,
                parent_epic,
            } => {
                let config_path = get_configuration_path(root)?;
                let configuration = load_project_configuration(&config_path)?;
                let base_config = configuration.snyk.as_ref().ok_or_else(|| {
                    KanbusError::Configuration("no snyk configuration in .kanbus.yml".to_string())
                })?;
                let mut snyk_config = base_config.clone();
                if let Some(sev) = min_severity {
                    snyk_config.min_severity = sev;
                }
                if let Some(oid) = org_id {
                    snyk_config.org_id = oid;
                }
                if parent_epic.is_some() {
                    snyk_config.parent_epic = parent_epic;
                }
                if dry_run {
                    println!("Dry run — no files will be written.\n");
                }
                let result =
                    pull_from_snyk(root, &snyk_config, &configuration.project_key, dry_run)?;
                Ok(Some(format!(
                    "pulled {} new, updated {} existing, skipped {} duplicates",
                    result.pulled, result.updated, result.skipped
                )))
            }
        },
        Commands::GithubSecurity { command } => match command {
            GithubSecurityCommands::Dependabot { command } => match command {
                DependabotCommands::Pull {
                    dry_run,
                    repo,
                    min_severity,
                    state,
                    parent_epic,
                } => {
                    let config_path = get_configuration_path(root)?;
                    let configuration = load_project_configuration(&config_path)?;
                    let mut github_security_config = configuration
                        .github_security
                        .clone()
                        .unwrap_or(crate::models::GithubSecurityConfiguration {
                            repo: None,
                            dependabot: None,
                        });
                    let mut dependabot_config = github_security_config
                        .dependabot
                        .clone()
                        .unwrap_or_default();
                    if let Some(value) = min_severity {
                        dependabot_config.min_severity = value;
                    }
                    if let Some(value) = state {
                        dependabot_config.state = value;
                    }
                    if parent_epic.is_some() {
                        dependabot_config.parent_epic = parent_epic;
                    }
                    if repo.is_some() {
                        github_security_config.repo = repo;
                    }
                    github_security_config.dependabot = Some(dependabot_config);

                    if dry_run {
                        println!("Dry run — no files will be written.\n");
                    }

                    let result = if beads_mode {
                        pull_dependabot_from_github_beads(
                            &root_for_beads,
                            &github_security_config,
                            dry_run,
                        )?
                    } else {
                        pull_dependabot_from_github(
                            root,
                            &github_security_config,
                            &configuration.project_key,
                            dry_run,
                        )?
                    };
                    Ok(Some(format!(
                        "pulled {} new, updated {} existing, skipped {} duplicates",
                        result.pulled, result.updated, result.skipped
                    )))
                }
            },
        },
        Commands::Migrate {
            target: Some(_),
            into_existing: _,
        } => crate::migration::migrate_project_id(&root_for_beads).map(Some),
        Commands::Migrate {
            target: None,
            into_existing,
        } => {
            let result = if into_existing {
                migrate_from_beads_into_project(&root_for_beads)?
            } else {
                migrate_from_beads(&root_for_beads)?
            };
            Ok(Some(format!("migrated {} issues", result.issue_count)))
        }
        Commands::Doctor => {
            let result = run_doctor(root)?;
            let ai_credentials_line = if result.ai_credential_source == "not set" {
                format!(
                    "ai credentials: {} not set (run kbs setup ai)",
                    crate::ai_credentials::DEFAULT_API_KEY_VARIABLE
                )
            } else {
                format!(
                    "ai credentials: {} from {}",
                    crate::ai_credentials::DEFAULT_API_KEY_VARIABLE,
                    result.ai_credential_source
                )
            };
            let methodologies_line = if result.methodology_names.is_empty() {
                "methodologies: none".to_string()
            } else {
                format!("methodologies: {}", result.methodology_names.join(", "))
            };
            let mut doctor_lines = vec![
                format!("ok {}", result.project_dir.display()),
                ai_credentials_line,
                methodologies_line,
            ];
            if result.project_management_file_is_current == Some(false) {
                doctor_lines.push(
                    "warning: CONTRIBUTING_AGENT.md differs from what the configured methodologies generate; run kbs setup agents --force to regenerate it (this replaces hand edits)".to_string(),
                );
            }
            if let Some(events_warning) = &result.events_gitignore_warning {
                doctor_lines.push(format!("warning: {events_warning}"));
            }
            if let Some(realtime_warning) = &result.realtime_project_id_warning {
                doctor_lines.push(format!("warning: {realtime_warning}"));
            }
            Ok(Some(doctor_lines.join("\n")))
        }
        Commands::Daemon { root } => {
            run_daemon(Path::new(&root))?;
            Ok(None)
        }
        Commands::Wiki { command } => match command {
            WikiCommands::Render { page, json, html } => {
                let link_problems = check_wiki_page_links(root, &page)?;
                for problem in &link_problems {
                    crate::rich_text_signals::emit_stderr_line(&format_wiki_link_problem(
                        problem, true,
                    ));
                }
                let request = WikiRenderRequest {
                    root: root.to_path_buf(),
                    page_path: Path::new(&page).to_path_buf(),
                };
                let output = render_wiki_page(&request)?;
                let rendered_html = if json || html {
                    convert_wiki_markdown_to_html(&output)?
                } else {
                    String::new()
                };
                if json {
                    let resolved_page = resolve_wiki_page_path(root, &page)?;
                    Ok(Some(format_wiki_render_json(
                        &resolved_page.to_string_lossy(),
                        &output,
                        &rendered_html,
                    )))
                } else if html {
                    Ok(Some(rendered_html))
                } else {
                    Ok(Some(output))
                }
            }
            WikiCommands::List { json, limit } => {
                let pages = apply_wiki_page_limit(list_wiki_pages(root)?, limit);
                if json {
                    Ok(Some(format_wiki_list_json(&pages)))
                } else {
                    Ok(Some(pages.join("\n")))
                }
            }
            WikiCommands::Search { query, json, limit } => {
                let pages = apply_wiki_page_limit(search_wiki_pages(root, &query)?, limit);
                if json {
                    Ok(Some(format_wiki_search_json(&query, &pages)))
                } else if pages.is_empty() {
                    Ok(Some("0 results".to_string()))
                } else {
                    Ok(Some(pages.join("\n")))
                }
            }
            WikiCommands::Init => {
                let index_path = init_wiki(root)?;
                Ok(Some(index_path))
            }
            WikiCommands::Show { page } => {
                let output = show_wiki_page(root, &page)?;
                Ok(Some(output))
            }
            WikiCommands::Lint | WikiCommands::Check => {
                let problems = lint_wiki(root)?;
                if problems.is_empty() {
                    Ok(Some("wiki lint: ok".to_string()))
                } else {
                    let messages: Vec<String> = problems
                        .iter()
                        .map(|problem| format_wiki_link_problem(problem, false))
                        .collect();
                    Err(KanbusError::IssueOperation(messages.join("\n")))
                }
            }
        },
        Commands::Edit { command } => match command {
            EditCommands::View { path, view_range } => {
                let path_buf = Path::new(&path).to_path_buf();
                let range = view_range.and_then(|v| {
                    if v.len() == 2 {
                        Some((v[0], v[1]))
                    } else {
                        None
                    }
                });
                let output = edit_view(root, &path_buf, range)?;
                Ok(Some(output))
            }
            EditCommands::StrReplace {
                path,
                old_str,
                new_str,
            } => {
                let path_buf = Path::new(&path).to_path_buf();
                let output = edit_str_replace(root, &path_buf, &old_str, &new_str)?;
                Ok(Some(output))
            }
            EditCommands::Create { path, file_text } => {
                let path_buf = Path::new(&path).to_path_buf();
                let output = edit_create(root, &path_buf, &file_text)?;
                Ok(Some(output))
            }
            EditCommands::Insert {
                path,
                insert_line,
                insert_text,
            } => {
                let path_buf = Path::new(&path).to_path_buf();
                let output = edit_insert(root, &path_buf, insert_line, &insert_text)?;
                Ok(Some(output))
            }
        },
        Commands::Gossip { command } => match command {
            GossipCommands::Broker { socket } => {
                crate::gossip::run_gossip_broker(root, socket)?;
                Ok(None)
            }
            GossipCommands::Watch {
                project,
                transport,
                broker,
                autostart,
                no_autostart,
                keepalive,
                no_keepalive,
                print_envelopes,
            } => {
                let autostart_override = if autostart {
                    Some(true)
                } else if no_autostart {
                    Some(false)
                } else {
                    None
                };
                let keepalive_override = if keepalive {
                    Some(true)
                } else if no_keepalive {
                    Some(false)
                } else {
                    None
                };
                crate::gossip::run_gossip_watch(
                    root,
                    project,
                    transport,
                    broker,
                    autostart_override,
                    keepalive_override,
                    print_envelopes,
                )?;
                Ok(None)
            }
        },
        Commands::Overlay { command } => match command {
            OverlayCommands::Gc { project, all } => {
                let count = crate::overlay::gc_overlay_for_projects(root, project, all)?;
                Ok(Some(format!("overlay gc complete ({count} project(s))")))
            }
            OverlayCommands::Reconcile {
                project,
                all,
                prune,
                dry_run,
            } => {
                let stats = crate::overlay::reconcile_overlay_for_projects(
                    root, project, all, prune, dry_run,
                )?;
                Ok(Some(format!(
                    "overlay reconcile complete (projects={}, scanned={}, updated={}, removed={}, pruned={})",
                    stats.projects,
                    stats.issues_scanned,
                    stats.issues_updated,
                    stats.issues_removed,
                    stats.fields_pruned
                )))
            }
            OverlayCommands::InstallHooks => {
                crate::overlay::install_overlay_hooks(root)?;
                Ok(Some("overlay hooks installed".to_string()))
            }
        },
        Commands::Hooks { command } => match command {
            HooksCommands::List => {
                let mut rows = list_hooks(root)?;
                rows.sort_by(|a, b| {
                    a.source
                        .cmp(&b.source)
                        .then(a.phase.cmp(&b.phase))
                        .then(a.event.cmp(&b.event))
                        .then(a.id.cmp(&b.id))
                });
                if rows.is_empty() {
                    return Ok(Some("No hooks configured.".to_string()));
                }
                let lines = rows
                    .iter()
                    .map(|row| {
                        let timeout = row
                            .timeout_ms
                            .map(|value| value.to_string())
                            .unwrap_or_else(|| "default".to_string());
                        format!(
                            "[{}] {} {} {}\n  command: {}\n  blocking: {} timeout_ms: {}",
                            row.source,
                            row.phase,
                            row.event,
                            row.id,
                            row.command,
                            row.blocking,
                            timeout
                        )
                    })
                    .collect::<Vec<_>>();
                Ok(Some(lines.join("\n")))
            }
            HooksCommands::Trust => {
                let (configuration, repository_root) =
                    crate::hooks::resolve_hook_configuration(root)?;
                crate::hook_trust::trust_repository_hooks(&repository_root, &configuration)?;
                Ok(Some(format!(
                    "Hooks are now trusted for {}.",
                    repository_root.display()
                )))
            }
            HooksCommands::Untrust => {
                let (_, repository_root) = crate::hooks::resolve_hook_configuration(root)?;
                let removed = crate::hook_trust::untrust_repository_hooks(&repository_root)?;
                Ok(Some(if removed {
                    format!(
                        "Hooks are no longer trusted for {}.",
                        repository_root.display()
                    )
                } else {
                    format!("Hooks were not trusted for {}.", repository_root.display())
                }))
            }
            HooksCommands::Validate => {
                let issues = validate_hooks(root)?;
                if issues.is_empty() {
                    return Ok(Some("Hook configuration is valid.".to_string()));
                }
                let mut lines = vec![format!("Found {} hook validation issue(s):", issues.len())];
                lines.extend(issues.iter().map(|issue| format!("- {issue}")));
                Err(KanbusError::IssueOperation(lines.join("\n")))
            }
        },
        Commands::Policy { command } => match command {
            PolicyCommands::Check { identifier } => {
                use crate::config_loader::load_project_configuration;
                use crate::file_io::get_configuration_path;
                use crate::issue_lookup::load_issue_from_project;

                let lookup = load_issue_from_project(root, &identifier)?;
                let config_path = get_configuration_path(&lookup.project_dir)?;
                let configuration = load_project_configuration(&config_path)?;
                let policies_dir = lookup.project_dir.join("policies");

                if !policies_dir.is_dir() {
                    return Ok(Some("No policies directory found".to_string()));
                }

                let policy_documents = crate::policy_loader::load_policies(&policies_dir)?;
                if policy_documents.is_empty() {
                    return Ok(Some("No policy files found".to_string()));
                }

                let issues_dir = lookup.project_dir.join("issues");
                let all_issues = crate::issue_listing::load_issues_from_directory(&issues_dir)?;
                let context = crate::policy_context::PolicyContext {
                    current_issue: Some(lookup.issue.clone()),
                    proposed_issue: lookup.issue.clone(),
                    transition: None,
                    operation: crate::policy_context::PolicyOperation::Update,
                    project_configuration: configuration,
                    all_issues,
                };

                use crate::policy_evaluator::{
                    evaluate_policies_with_options, PolicyEvaluationOptions,
                };

                if let Err(violations) = evaluate_policies_with_options(
                    &context,
                    &policy_documents,
                    &PolicyEvaluationOptions {
                        collect_all_violations: true,
                        ..PolicyEvaluationOptions::default()
                    },
                ) {
                    let mut error_msg = format!("Found {} policy violation(s):", violations.len());
                    for (i, v) in violations.iter().enumerate() {
                        error_msg.push_str(&format!("\n\n{}. {}", i + 1, v));
                    }
                    return Err(KanbusError::IssueOperation(error_msg));
                }
                Ok(Some(format!("All policies passed for {}", identifier)))
            }
            PolicyCommands::Guide { identifier } => {
                use crate::issue_lookup::load_issue_from_project;
                use crate::policy_context::PolicyOperation;
                use crate::policy_guidance::{
                    collect_guidance_for_issue, sorted_deduped_guidance_items,
                };

                let lookup = load_issue_from_project(root, &identifier)?;
                let guide_root = lookup.project_dir.parent().unwrap_or(root);
                let report =
                    collect_guidance_for_issue(guide_root, &lookup.issue, PolicyOperation::View)?;

                if !report.violations.is_empty() {
                    let mut error_msg = format!(
                        "Found {} policy validation issue(s) while generating guidance:",
                        report.violations.len()
                    );
                    for (index, violation) in report.violations.iter().enumerate() {
                        error_msg.push_str(&format!("\n\n{}. {}", index + 1, violation));
                    }
                    return Err(KanbusError::IssueOperation(error_msg));
                }

                let items = sorted_deduped_guidance_items(&report.guidance_items);
                if items.is_empty() {
                    return Ok(Some(format!("No guidance for {}", identifier)));
                }
                for item in items {
                    let prefix =
                        if item.severity == crate::policy_evaluator::GuidanceSeverity::Warning {
                            "GUIDANCE WARNING"
                        } else {
                            "GUIDANCE SUGGESTION"
                        };
                    crate::rich_text_signals::emit_stderr_line(&format!(
                        "{prefix}: {}",
                        item.message
                    ));
                    for explanation in item.explanations {
                        crate::rich_text_signals::emit_stderr_line(&format!(
                            "  Explanation: {explanation}"
                        ));
                    }
                }
                Ok(None)
            }
            PolicyCommands::List => {
                use crate::project::load_project_directory;

                let project_dir = load_project_directory(root)?;
                let policies_dir = project_dir.join("policies");

                if !policies_dir.is_dir() {
                    return Ok(Some("No policies directory found".to_string()));
                }

                let policy_documents = crate::policy_loader::load_policies(&policies_dir)?;
                if policy_documents.is_empty() {
                    return Ok(Some("No policy files found".to_string()));
                }

                let mut output = String::new();
                for (filename, feature) in &policy_documents {
                    output.push_str(&format!("{}\n  Feature: {}\n", filename, feature.name));
                    for scenario in &feature.scenarios {
                        output.push_str(&format!("    Scenario: {}\n", scenario.name));
                    }
                    for rule in &feature.rules {
                        for scenario in &rule.scenarios {
                            output.push_str(&format!(
                                "    Rule: {} / {}\n",
                                rule.name, scenario.name
                            ));
                        }
                    }
                }
                Ok(Some(output))
            }
            PolicyCommands::Steps { category, search } => {
                use crate::policy_evaluator::STEP_REGISTRY;

                let mut output = String::new();
                for step in &STEP_REGISTRY.steps {
                    if let Some(ref cat) = category {
                        let cat_lower = cat.to_lowercase();
                        let step_cat = format!("{:?}", step.category).to_lowercase();
                        if cat_lower != step_cat {
                            continue;
                        }
                    }
                    if let Some(ref term) = search {
                        let term_lower = term.to_lowercase();
                        if !step.description.to_lowercase().contains(&term_lower)
                            && !step.usage_pattern.to_lowercase().contains(&term_lower)
                        {
                            continue;
                        }
                    }
                    output.push_str(&format!(
                        "{:?} - {}\n  Pattern: {}\n",
                        step.category, step.description, step.usage_pattern
                    ));
                }
                if output.is_empty() {
                    Ok(Some("No matching steps found".to_string()))
                } else {
                    Ok(Some(output))
                }
            }
            PolicyCommands::Validate => {
                use crate::policy_context::{PolicyContext, PolicyOperation};
                use crate::policy_evaluator::validate_policy_documents;
                use crate::project::load_project_directory;

                let project_dir = load_project_directory(root)?;
                let policies_dir = project_dir.join("policies");

                if !policies_dir.is_dir() {
                    return Ok(Some("No policies directory found".to_string()));
                }

                let policy_documents = crate::policy_loader::load_policies(&policies_dir)?;
                if policy_documents.is_empty() {
                    return Ok(Some("No policy files found".to_string()));
                }

                let config_path = get_configuration_path(&project_dir)?;
                let configuration = load_project_configuration(&config_path)?;
                let now = Utc::now();
                let validation_issue = IssueData {
                    identifier: "kanbus-policy-validate".to_string(),
                    title: "Policy Validation Context".to_string(),
                    description: String::new(),
                    issue_type: "task".to_string(),
                    status: configuration.initial_status.clone(),
                    priority: configuration.default_priority as i32,
                    assignee: None,
                    creator: None,
                    parent: None,
                    labels: Vec::new(),
                    dependencies: Vec::new(),
                    comments: Vec::new(),
                    created_at: now,
                    updated_at: now,
                    closed_at: None,
                    agent: None,
                    right_now_summary: None,
                    right_now_updated_at: None,
                    custom: std::collections::BTreeMap::new(),
                };
                let validation_context = PolicyContext {
                    current_issue: Some(validation_issue.clone()),
                    proposed_issue: validation_issue,
                    transition: None,
                    operation: PolicyOperation::Update,
                    project_configuration: configuration,
                    all_issues: Vec::new(),
                };
                let validation_violations =
                    validate_policy_documents(&validation_context, &policy_documents);
                if !validation_violations.is_empty() {
                    let mut error_msg = format!(
                        "Found {} policy validation issue(s):",
                        validation_violations.len()
                    );
                    for (index, violation) in validation_violations.iter().enumerate() {
                        error_msg.push_str(&format!("\n\n{}. {}", index + 1, violation));
                    }
                    return Err(KanbusError::IssueOperation(error_msg));
                }

                Ok(Some(format!(
                    "All {} policy files are valid",
                    policy_documents.len()
                )))
            }
        },
        Commands::Cloud { command } => match command {
            CloudCommands::Token { command } => match command {
                CloudTokenCommands::Create {
                    base_url,
                    id_token,
                    account,
                    project,
                    scopes,
                    days,
                } => {
                    let base_url = resolve_cloud_base_url(base_url)?;
                    let id_token = resolve_cloud_id_token(id_token)?;
                    let parsed_scopes = scopes
                        .split(',')
                        .map(|scope| scope.trim().to_string())
                        .filter(|scope| !scope.is_empty())
                        .collect::<Vec<_>>();
                    if parsed_scopes.is_empty() {
                        return Err(KanbusError::IssueOperation(
                            "at least one scope is required".to_string(),
                        ));
                    }
                    let output = create_cloud_token(
                        &base_url,
                        &id_token,
                        &account,
                        &project,
                        parsed_scopes,
                        days,
                    )?;
                    Ok(Some(output))
                }
                CloudTokenCommands::List {
                    base_url,
                    id_token,
                    account,
                    project,
                } => {
                    let base_url = resolve_cloud_base_url(base_url)?;
                    let id_token = resolve_cloud_id_token(id_token)?;
                    let output = list_cloud_tokens(
                        &base_url,
                        &id_token,
                        account.as_deref(),
                        project.as_deref(),
                    )?;
                    Ok(Some(output))
                }
                CloudTokenCommands::Revoke {
                    base_url,
                    id_token,
                    token_id,
                } => {
                    let base_url = resolve_cloud_base_url(base_url)?;
                    let id_token = resolve_cloud_id_token(id_token)?;
                    let output = revoke_cloud_token(&base_url, &id_token, &token_id)?;
                    Ok(Some(output))
                }
            },
        },
        Commands::Console { command } => match command {
            ConsoleCommands::Snapshot => {
                let snapshot = build_console_snapshot(root)?;
                let payload = serde_json::to_string_pretty(&snapshot)
                    .map_err(|error| KanbusError::Io(error.to_string()))?;
                Ok(Some(payload))
            }
            ConsoleCommands::Log { output, url } => {
                stream_console_telemetry(root, output, url)?;
                Ok(None)
            }
            ConsoleCommands::Focus { .. } => Err(deprecated_console_control_error("focus")),
            ConsoleCommands::Unfocus => Err(deprecated_console_control_error("unfocus")),
            ConsoleCommands::View { .. } => Err(deprecated_console_control_error("view")),
            ConsoleCommands::Search { .. } => Err(deprecated_console_control_error("search")),
            ConsoleCommands::Maximize => Err(deprecated_console_control_error("maximize")),
            ConsoleCommands::Restore => Err(deprecated_console_control_error("restore")),
            ConsoleCommands::CloseDetail => Err(deprecated_console_control_error("close-detail")),
            ConsoleCommands::ToggleSettings => {
                Err(deprecated_console_control_error("toggle-settings"))
            }
            ConsoleCommands::Reload => Err(deprecated_console_control_error("reload")),
            ConsoleCommands::SetSetting { .. } => {
                Err(deprecated_console_control_error("set-setting"))
            }
            ConsoleCommands::CollapseColumn { .. } => {
                Err(deprecated_console_control_error("collapse-column"))
            }
            ConsoleCommands::ExpandColumn { .. } => {
                Err(deprecated_console_control_error("expand-column"))
            }
            ConsoleCommands::Select { .. } => Err(deprecated_console_control_error("select")),
            ConsoleCommands::Status => {
                let root_clone = root.to_path_buf();
                let result = std::thread::spawn(move || fetch_console_ui_state(&root_clone))
                    .join()
                    .map_err(|_| {
                        KanbusError::IssueOperation("fetch thread panicked".to_string())
                    })?;
                let output = match result {
                    Ok(ui_state) => {
                        let focused = ui_state.focused_issue_id.as_deref().unwrap_or("none");
                        let view = ui_state.view_mode.as_deref().unwrap_or("none");
                        let search = ui_state.search_query.as_deref().unwrap_or("none");
                        format!("focus:  {focused}\nview:   {view}\nsearch: {search}")
                    }
                    Err(_) => "Console server is not running.".to_string(),
                };
                Ok(Some(output))
            }
            ConsoleCommands::Get { field } => {
                let field = field.as_str();
                if !matches!(field, "focus" | "view" | "search") {
                    return Err(KanbusError::IssueOperation(format!(
                        "Unknown field '{}'. Valid fields: focus, view, search",
                        field
                    )));
                }
                let root_clone = root.to_path_buf();
                let result = std::thread::spawn(move || fetch_console_ui_state(&root_clone))
                    .join()
                    .map_err(|_| {
                        KanbusError::IssueOperation("fetch thread panicked".to_string())
                    })?;
                match result {
                    Ok(ui_state) => {
                        let value = match field {
                            "focus" => ui_state
                                .focused_issue_id
                                .as_deref()
                                .unwrap_or("none")
                                .to_string(),
                            "view" => ui_state.view_mode.as_deref().unwrap_or("none").to_string(),
                            "search" => ui_state
                                .search_query
                                .as_deref()
                                .unwrap_or("none")
                                .to_string(),
                            _ => unreachable!("field validated"),
                        };
                        Ok(Some(value))
                    }
                    Err(_) => Ok(Some("Console server is not running.".to_string())),
                }
            }
            ConsoleCommands::Screenshot {
                output,
                mode,
                view,
                expand_all,
                expand_columns,
                collapse_columns,
            } => {
                let path = capture_console_screenshot(
                    root,
                    output,
                    Some(mode),
                    view,
                    expand_all,
                    expand_columns,
                    collapse_columns,
                )?;
                Ok(Some(path.to_string_lossy().to_string()))
            }
        },
        Commands::DaemonStatus => {
            let status = request_status(root).map_err(format_daemon_project_error)?;
            let payload = serde_json::to_string_pretty(&status)
                .map_err(|error| KanbusError::Io(error.to_string()))?;
            Ok(Some(payload))
        }

        Commands::DaemonStop => {
            let status = request_shutdown(root).map_err(format_daemon_project_error)?;
            let payload = serde_json::to_string_pretty(&status)
                .map_err(|error| KanbusError::Io(error.to_string()))?;
            Ok(Some(payload))
        }
        Commands::Lifecycle {
            command: lifecycle_cmd,
        } => match lifecycle_cmd {
            LifecycleCommands::Compact {
                all: _all,
                query: _query,
                dry_run,
                archived_only,
                max_items,
            } => {
                let output = crate::lifecycle_compaction::run_lifecycle_compaction(
                    root,
                    dry_run,
                    archived_only,
                    max_items,
                )?;
                Ok(Some(output))
            }
        },
        Commands::Summarize {
            identifier,
            dry_run,
        } => {
            if crate::test_hooks::var("KANBUS_TEST_AI_MOCK")
                .ok()
                .as_deref()
                == Some("1")
            {
                let messages = crate::summarize::compaction_summarize(root, &identifier, dry_run)?;
                let output = messages
                    .into_iter()
                    .map(|message| {
                        format!(
                            "{message}
"
                        )
                    })
                    .collect::<String>();
                Ok(if output.is_empty() {
                    None
                } else {
                    Some(output)
                })
            } else {
                let mut command = std::process::Command::new("kanbus");
                command.arg("summarize").arg(&identifier);
                if dry_run {
                    command.arg("--dry-run");
                }
                command.current_dir(root);
                let output = command.output().map_err(|error| {
                    crate::error::KanbusError::Io(format!(
                        "Failed to execute 'kanbus summarize': {error}"
                    ))
                })?;
                let stdout_str = String::from_utf8_lossy(&output.stdout).to_string();
                let stderr_str = String::from_utf8_lossy(&output.stderr).to_string();
                if !stderr_str.is_empty() {
                    eprint!("{}", stderr_str);
                }
                if !output.status.success() {
                    return Err(crate::error::KanbusError::Io(format!(
                        "Command 'kanbus summarize' failed with exit code {}",
                        output.status.code().unwrap_or(1)
                    )));
                }
                Ok(Some(stdout_str))
            }
        }
        Commands::Cost { days } => Ok(Some(crate::llm_cost::build_llm_cost_report(root, days)?)),
    }
}

/// Run the CLI using process arguments and current directory.
///
/// # Errors
///
/// Returns `KanbusError` if execution fails.
pub fn run_from_env() -> Result<(), KanbusError> {
    let args = rewrite_alias_args(std::env::args_os());
    run_from_args(args, Path::new("."))
}

fn rewrite_alias_args<I>(args: I) -> Vec<OsString>
where
    I: IntoIterator<Item = OsString>,
{
    let mut iter = args.into_iter();
    let mut result: Vec<OsString> = iter.by_ref().take(1).collect();
    if let Some(first) = iter.next() {
        match first.to_str().unwrap_or("") {
            "issues" => {
                result.push("list".into());
                result.extend(iter);
            }
            "epics" => {
                result.push("list".into());
                result.push("--type".into());
                result.push("epic".into());
                result.extend(iter);
            }
            "tasks" => {
                result.push("list".into());
                result.push("--type".into());
                result.push("task".into());
                result.extend(iter);
            }
            "stories" => {
                result.push("list".into());
                result.push("--type".into());
                result.push("story".into());
                result.extend(iter);
            }
            "bugs" => {
                result.push("list".into());
                result.push("--type".into());
                result.push("bug".into());
                result.extend(iter);
            }
            _ => {
                result.push(first);
                result.extend(iter);
            }
        }
    }
    result
}

fn sort_timestamp(issue: &IssueData) -> f64 {
    let timestamp = issue.closed_at.unwrap_or(issue.updated_at);
    timestamp.timestamp() as f64
}

fn format_ready_line(issue: &IssueData) -> String {
    let prefix = issue
        .custom
        .get("project_path")
        .and_then(|value| value.as_str())
        .map(|value| format!("{value} "))
        .unwrap_or_default();
    format!("{prefix}{}", issue.identifier)
}

fn is_issue_blocked(issue: &IssueData) -> bool {
    issue
        .dependencies
        .iter()
        .any(|dependency| dependency.dependency_type == "blocked-by")
}

fn format_daemon_project_error(error: KanbusError) -> KanbusError {
    match error {
        KanbusError::IssueOperation(message)
            if message.starts_with("multiple projects found") =>
        {
            KanbusError::IssueOperation(
                "multiple projects found. Run this command from a directory containing a single project/ folder.".to_string(),
            )
        }
        KanbusError::IssueOperation(message) if message == "project not initialized" => {
            KanbusError::IssueOperation(
                "project not initialized. Run \"kanbus init\" to create a project/ folder."
                    .to_string(),
            )
        }
        other => other,
    }
}

fn fetch_console_ui_state(
    root: &Path,
) -> Result<crate::console_ui_state::ConsoleUiState, KanbusError> {
    use crate::console_ui_state::ConsoleUiState;
    use reqwest::blocking::Client;

    let config_path = get_configuration_path(root)?;
    let config = load_project_configuration(&config_path)?;
    let port = config.console_port.unwrap_or(5174);
    let url = format!("http://127.0.0.1:{port}/api/ui-state");

    let client = Client::new();
    let response = client
        .get(&url)
        .timeout(std::time::Duration::from_secs(3))
        .send()
        .map_err(|e| KanbusError::IssueOperation(e.to_string()))?;

    let ui_state: ConsoleUiState = response
        .json()
        .map_err(|e| KanbusError::IssueOperation(e.to_string()))?;

    Ok(ui_state)
}

fn resolve_cloud_base_url(cli_value: Option<String>) -> Result<String, KanbusError> {
    if let Some(value) = cli_value {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }
    if let Ok(value) = std::env::var("KANBUS_CLOUD_API_BASE_URL") {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }
    Err(KanbusError::IssueOperation(
        "cloud base URL is required (use --base-url or KANBUS_CLOUD_API_BASE_URL)".to_string(),
    ))
}

fn resolve_cloud_id_token(cli_value: Option<String>) -> Result<String, KanbusError> {
    if let Some(value) = cli_value {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }
    if let Ok(value) = std::env::var("KANBUS_CLOUD_ID_TOKEN") {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }
    Err(KanbusError::IssueOperation(
        "admin ID token is required (use --id-token or KANBUS_CLOUD_ID_TOKEN)".to_string(),
    ))
}

fn should_use_color() -> bool {
    use std::io::IsTerminal;
    std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    use std::sync::{Mutex, OnceLock};

    fn env_guard() -> std::sync::MutexGuard<'static, ()> {
        static ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        ENV_LOCK
            .get_or_init(|| Mutex::new(()))
            .lock()
            .expect("env lock")
    }

    fn issue(identifier: &str) -> IssueData {
        let timestamp = Utc.with_ymd_and_hms(2026, 3, 6, 0, 0, 0).unwrap();
        IssueData {
            identifier: identifier.to_string(),
            title: "Issue".to_string(),
            description: String::new(),
            issue_type: "task".to_string(),
            status: "open".to_string(),
            priority: 2,
            assignee: None,
            creator: None,
            parent: None,
            labels: Vec::new(),
            dependencies: Vec::new(),
            comments: Vec::new(),
            created_at: timestamp,
            updated_at: timestamp,
            closed_at: None,
            agent: None,
            right_now_summary: None,
            right_now_updated_at: None,
            custom: std::collections::BTreeMap::new(),
        }
    }

    #[test]
    fn rewrite_alias_args_rewrites_issue_aliases() {
        let args = vec!["kanbus".into(), "epics".into(), "--json".into()];
        let rewritten = rewrite_alias_args(args);
        assert_eq!(
            rewritten,
            vec![
                OsString::from("kanbus"),
                OsString::from("list"),
                OsString::from("--type"),
                OsString::from("epic"),
                OsString::from("--json"),
            ]
        );
    }

    #[test]
    fn rewrite_alias_args_rewrites_task_alias() {
        let args = vec![
            "kanbus".into(),
            "tasks".into(),
            "--status".into(),
            "open".into(),
        ];
        let rewritten = rewrite_alias_args(args);
        assert_eq!(
            rewritten,
            vec![
                OsString::from("kanbus"),
                OsString::from("list"),
                OsString::from("--type"),
                OsString::from("task"),
                OsString::from("--status"),
                OsString::from("open"),
            ]
        );
    }

    #[test]
    fn rewrite_alias_args_rewrites_stories_and_bugs_aliases() {
        let stories = rewrite_alias_args(vec!["kanbus".into(), "stories".into()]);
        assert_eq!(
            stories,
            vec![
                OsString::from("kanbus"),
                OsString::from("list"),
                OsString::from("--type"),
                OsString::from("story"),
            ]
        );

        let bugs = rewrite_alias_args(vec!["kanbus".into(), "bugs".into()]);
        assert_eq!(
            bugs,
            vec![
                OsString::from("kanbus"),
                OsString::from("list"),
                OsString::from("--type"),
                OsString::from("bug"),
            ]
        );
    }

    #[test]
    fn rewrite_alias_args_passthrough_for_non_alias_and_empty_args() {
        let passthrough = rewrite_alias_args(vec![
            OsString::from("kanbus"),
            OsString::from("show"),
            OsString::from("kbs-1"),
        ]);
        assert_eq!(
            passthrough,
            vec![
                OsString::from("kanbus"),
                OsString::from("show"),
                OsString::from("kbs-1"),
            ]
        );

        let no_subcommand = rewrite_alias_args(vec![OsString::from("kanbus")]);
        assert_eq!(no_subcommand, vec![OsString::from("kanbus")]);
    }

    #[test]
    fn format_ready_line_includes_project_path_prefix() {
        let mut data = issue("kanbus-123456");
        data.custom.insert(
            "project_path".to_string(),
            serde_json::Value::String("alpha/project".to_string()),
        );

        assert_eq!(format_ready_line(&data), "alpha/project kanbus-123456");
    }

    #[test]
    fn format_ready_line_without_project_path() {
        let data = issue("kanbus-654321");
        assert_eq!(format_ready_line(&data), "kanbus-654321");
    }

    #[test]
    fn sort_timestamp_prefers_closed_at_when_present() {
        let mut data = issue("kanbus-0001");
        let closed = Utc.with_ymd_and_hms(2026, 3, 8, 0, 0, 0).unwrap();
        data.closed_at = Some(closed);
        let updated = sort_timestamp(&data);
        assert_eq!(updated, closed.timestamp() as f64);
    }

    #[test]
    fn blocked_issue_detection_checks_blocked_by_dependencies() {
        let mut data = issue("kanbus-123456");
        data.dependencies.push(crate::models::DependencyLink {
            target: "kanbus-parent".to_string(),
            dependency_type: "blocked-by".to_string(),
        });

        assert!(is_issue_blocked(&data));
    }

    #[test]
    fn format_daemon_project_error_rewrites_known_messages() {
        let rewritten = format_daemon_project_error(KanbusError::IssueOperation(
            "project not initialized".to_string(),
        ));
        let KanbusError::IssueOperation(message) = rewritten else {
            panic!("expected issue operation");
        };
        assert!(message.contains("Run \"kanbus init\""));
    }

    #[test]
    fn format_daemon_project_error_handles_multiple_projects_and_passthrough() {
        let rewritten = format_daemon_project_error(KanbusError::IssueOperation(
            "multiple projects found under root".to_string(),
        ));
        let KanbusError::IssueOperation(message) = rewritten else {
            panic!("expected issue operation");
        };
        assert!(message.contains("directory containing a single project/ folder"));

        let passthrough =
            format_daemon_project_error(KanbusError::IssueOperation("something else".to_string()));
        let KanbusError::IssueOperation(message) = passthrough else {
            panic!("expected issue operation");
        };
        assert_eq!(message, "something else");
    }

    #[test]
    fn should_check_project_structure_skips_init_and_setup() {
        assert!(!should_check_project_structure(&Commands::Init {
            local: false
        }));
        assert!(!should_check_project_structure(&Commands::Setup {
            command: SetupCommands::Agents { force: false },
        }));
        assert!(should_check_project_structure(&Commands::List {
            status: None,
            issue_type: None,
            assignee: None,
            label: None,
            parent: None,
            sort: None,
            search: None,
            project: Vec::new(),
            no_local: false,
            local_only: false,
            limit: None,
            all: false,
            porcelain: false,
            full_ids: false,
            json: false,
        }));
    }

    #[test]
    fn resolve_cloud_base_url_prefers_cli_then_env() {
        let _guard = env_guard();
        std::env::set_var("KANBUS_CLOUD_API_BASE_URL", "https://env.example");
        let cli_value =
            resolve_cloud_base_url(Some(" https://cli.example ".to_string())).expect("cli value");
        assert_eq!(cli_value, "https://cli.example");

        let env_value = resolve_cloud_base_url(None).expect("env value");
        assert_eq!(env_value, "https://env.example");
        std::env::remove_var("KANBUS_CLOUD_API_BASE_URL");
    }

    #[test]
    fn resolve_cloud_id_token_errors_when_unset() {
        let _guard = env_guard();
        std::env::remove_var("KANBUS_CLOUD_ID_TOKEN");
        let result = resolve_cloud_id_token(None);
        assert!(matches!(result, Err(KanbusError::IssueOperation(_))));
    }

    #[test]
    fn resolve_cloud_id_token_prefers_cli_then_env() {
        let _guard = env_guard();
        std::env::set_var("KANBUS_CLOUD_ID_TOKEN", "env-token");
        let cli = resolve_cloud_id_token(Some(" cli-token ".to_string())).expect("cli token");
        assert_eq!(cli, "cli-token");

        let env_only = resolve_cloud_id_token(None).expect("env token");
        assert_eq!(env_only, "env-token");
        std::env::remove_var("KANBUS_CLOUD_ID_TOKEN");
    }

    #[test]
    fn resolve_cloud_base_url_errors_when_cli_and_env_are_blank() {
        let _guard = env_guard();
        std::env::set_var("KANBUS_CLOUD_API_BASE_URL", "   ");
        let result = resolve_cloud_base_url(Some("   ".to_string()));
        std::env::remove_var("KANBUS_CLOUD_API_BASE_URL");
        assert!(matches!(result, Err(KanbusError::IssueOperation(_))));
    }

    #[test]
    fn resolve_cloud_id_token_ignores_blank_env_value() {
        let _guard = env_guard();
        std::env::set_var("KANBUS_CLOUD_ID_TOKEN", "   ");
        let result = resolve_cloud_id_token(None);
        std::env::remove_var("KANBUS_CLOUD_ID_TOKEN");
        assert!(matches!(result, Err(KanbusError::IssueOperation(_))));
    }

    #[test]
    fn resolve_beads_mode_returns_false_for_uninitialized_root() {
        let (beads_mode, forced) = resolve_beads_mode(None, false);
        assert!(!beads_mode);
        assert!(!forced);
    }

    #[test]
    fn resolve_beads_mode_reads_configuration_flag() {
        let temp = tempfile::tempdir().expect("tempdir");
        let mut config = crate::config::default_project_configuration();
        config.beads_compatibility = true;
        let yaml = serde_yaml::to_string(&config).expect("serialize config");
        std::fs::write(temp.path().join(".kanbus.yml"), yaml).expect("write config");

        let context = ProjectContext::require(temp.path()).expect("project context");
        let (beads_mode, forced) = resolve_beads_mode(Some(&context), false);
        assert!(beads_mode);
        assert!(!forced);
    }

    #[test]
    fn beads_root_prefers_configuration_parent() {
        let temp = tempfile::tempdir().expect("tempdir");
        let nested = temp.path().join("nested").join("child");
        std::fs::create_dir_all(&nested).expect("mkdir nested");
        let config = crate::config::default_project_configuration();
        let yaml = serde_yaml::to_string(&config).expect("serialize config");
        std::fs::write(temp.path().join(".kanbus.yml"), yaml).expect("write config");

        let context = ProjectContext::require(&nested).expect("project context");
        assert_eq!(beads_root(&nested, Some(&context)), temp.path());
    }
}

#[cfg(test)]
mod additional_cli_tests {
    use super::*;
    use crate::models::{DependencyLink, IssueComment, IssueData};
    use chrono::{TimeZone, Utc};
    use std::collections::BTreeMap;

    #[test]
    fn test_merge_issue_views_full_coverage() {
        let beads = IssueData {
            identifier: "test-1".to_string(),
            title: "beads title".to_string(),
            description: "".to_string(),
            issue_type: "task".to_string(),
            status: "open".to_string(),
            priority: 1,
            assignee: None,
            creator: None,
            parent: None,
            labels: vec![],
            dependencies: vec![DependencyLink {
                target: "test-2".to_string(),
                dependency_type: "blocks".to_string(),
            }],
            comments: vec![IssueComment {
                id: None,
                author: "alice".to_string(),
                text: Some("c1".to_string()),
                created_at: Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap(),

                comment_type: "comment".to_string(),
                data: BTreeMap::new(),
                agent: None,
            }],
            created_at: Utc::now(),
            updated_at: Utc::now(),
            closed_at: None,
            agent: None,
            right_now_summary: None,
            right_now_updated_at: None,
            custom: BTreeMap::new(),
        };

        let project = IssueData {
            identifier: "test-1".to_string(),
            title: "project title".to_string(),
            description: "proj desc".to_string(),
            issue_type: "task".to_string(),
            status: "open".to_string(),
            priority: 1,
            assignee: Some("bob".to_string()),
            creator: Some("alice".to_string()),
            parent: Some("epic-1".to_string()),
            labels: vec!["bug".to_string()],
            dependencies: vec![
                DependencyLink {
                    target: "test-2".to_string(),
                    dependency_type: "blocks".to_string(),
                },
                DependencyLink {
                    target: "test-3".to_string(),
                    dependency_type: "relates-to".to_string(),
                },
            ],
            comments: vec![
                IssueComment {
                    id: None,
                    author: "alice".to_string(),
                    text: Some("c1".to_string()),
                    created_at: Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap(),
                    comment_type: "comment".to_string(),
                    data: BTreeMap::new(),
                    agent: None,
                },
                IssueComment {
                    id: None,
                    author: "bob".to_string(),
                    text: Some("c2".to_string()),
                    created_at: Utc.with_ymd_and_hms(2020, 1, 2, 0, 0, 0).unwrap(),
                    comment_type: "comment".to_string(),
                    data: BTreeMap::new(),
                    agent: None,
                },
            ],
            created_at: Utc::now(),
            updated_at: Utc::now(),
            closed_at: None,
            agent: None,
            right_now_summary: None,
            right_now_updated_at: None,
            custom: BTreeMap::from([("k1".to_string(), serde_json::json!("v1"))]),
        };

        let merged = merge_issue_views(beads, project);
        assert_eq!(merged.description, "proj desc");
        assert_eq!(merged.parent.as_deref(), Some("epic-1"));
        assert_eq!(merged.assignee.as_deref(), Some("bob"));
        assert_eq!(merged.creator.as_deref(), Some("alice"));
        assert_eq!(merged.labels, vec!["bug".to_string()]);
        assert_eq!(merged.dependencies.len(), 2);
        assert_eq!(merged.comments.len(), 2);
        assert_eq!(merged.custom.get("k1").unwrap().as_str().unwrap(), "v1");
    }

    fn setup_ai_env_guard() -> std::sync::MutexGuard<'static, ()> {
        static ENV_LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
        // Recover from poisoning so one flaky test panicking while holding
        // this lock doesn't cascade into every later test that locks it.
        ENV_LOCK
            .get_or_init(|| std::sync::Mutex::new(()))
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Env var prefixes/exact keys stripped by `with_redirected_home`, in
    /// addition to redirecting HOME. Redirecting HOME alone is not enough:
    /// `config_loader::load_dotenv` sets these vars into the *process*
    /// environment via `env::set_var` the first time any test anywhere in
    /// this ~500-test binary loads a real `~/.kanbus.env` (before HOME is
    /// redirected here), and nothing ever clears them afterward. Once set,
    /// `resolve_api_key_source`/`apply_environment_overrides` keep reading
    /// that stale value regardless of HOME, so this helper's own HOME
    /// isolation cannot undo an earlier test's leak unless it also strips
    /// the vars explicitly. Mirrors `gossip::tests::IsolatedHomeGuard` and
    /// `tests/cucumber.rs::isolate_process_environment_for_cucumber_suite`.
    const REDIRECTED_HOME_STRIPPED_PREFIXES: [&str; 3] =
        ["KANBUS_REALTIME_", "KANBUS_COORDINATION_", "LITELLM_"];
    const REDIRECTED_HOME_STRIPPED_EXACT_KEYS: [&str; 1] = ["OPENAI_API_KEY"];

    fn with_redirected_home<F: FnOnce(&Path)>(body: F) {
        let home_dir = tempfile::tempdir().expect("home tempdir");
        let saved_home = std::env::var_os("HOME");
        std::env::set_var("HOME", home_dir.path());

        let keys_to_strip: Vec<String> = std::env::vars()
            .map(|(key, _)| key)
            .filter(|key| {
                REDIRECTED_HOME_STRIPPED_EXACT_KEYS.contains(&key.as_str())
                    || REDIRECTED_HOME_STRIPPED_PREFIXES
                        .iter()
                        .any(|prefix| key.starts_with(prefix))
            })
            .collect();
        let saved_stripped: Vec<(String, Option<std::ffi::OsString>)> = keys_to_strip
            .into_iter()
            .map(|key| {
                let value = std::env::var_os(&key);
                std::env::remove_var(&key);
                (key, value)
            })
            .collect();

        body(home_dir.path());

        match saved_home {
            Some(value) => std::env::set_var("HOME", value),
            None => std::env::remove_var("HOME"),
        }
        for (key, value) in saved_stripped {
            match value {
                Some(value) => std::env::set_var(&key, value),
                None => std::env::remove_var(&key),
            }
        }
    }

    #[test]
    fn is_valid_environment_variable_name_accepts_and_rejects() {
        assert!(is_valid_environment_variable_name("OPENAI_API_KEY"));
        assert!(is_valid_environment_variable_name("A"));
        assert!(is_valid_environment_variable_name("A1_B2"));
        assert!(!is_valid_environment_variable_name(""));
        assert!(!is_valid_environment_variable_name("1ABC"));
        assert!(!is_valid_environment_variable_name("openai_api_key"));
        assert!(!is_valid_environment_variable_name("OPENAI-API-KEY"));
    }

    #[test]
    #[serial_test::serial]
    fn setup_ai_rejects_invalid_variable_name() {
        let _guard = setup_ai_env_guard();
        let root = tempfile::tempdir().expect("tempdir");
        let error = execute_setup_ai(
            root.path(),
            Some("value".to_string()),
            false,
            "not valid".to_string(),
            false,
        )
        .expect_err("invalid variable name should error");
        match error {
            KanbusError::IssueOperation(message) => {
                assert!(message.contains("invalid variable name"));
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    #[serial_test::serial]
    fn setup_ai_status_outside_project_reports_not_set() {
        let _guard = setup_ai_env_guard();
        with_redirected_home(|_home| {
            let root = tempfile::tempdir().expect("tempdir");
            let output =
                execute_setup_ai(root.path(), None, false, "OPENAI_API_KEY".to_string(), true)
                    .expect("status should succeed")
                    .expect("status should produce output");
            assert!(output.contains("OPENAI_API_KEY: not set"));
            assert!(output.contains("setup ai"));
        });
    }

    #[test]
    #[serial_test::serial]
    fn setup_ai_with_key_writes_congregation_file() {
        let _guard = setup_ai_env_guard();
        with_redirected_home(|home| {
            let root = tempfile::tempdir().expect("tempdir");
            let output = execute_setup_ai(
                root.path(),
                Some("secret-value".to_string()),
                false,
                "OPENAI_API_KEY".to_string(),
                false,
            )
            .expect("setup should succeed")
            .expect("setup should produce output");
            assert!(output.contains("Saved OPENAI_API_KEY to ~/.kanbus.env"));
            assert!(!output.contains("secret-value"));

            let congregation_path = home.join(".kanbus.env");
            let contents = std::fs::read_to_string(&congregation_path).expect("read env file");
            assert!(contents.contains("OPENAI_API_KEY=secret-value"));
        });
    }

    #[test]
    #[serial_test::serial]
    fn setup_ai_without_key_non_interactive_errors() {
        let _guard = setup_ai_env_guard();
        std::env::remove_var("KANBUS_FORCE_INTERACTIVE");
        with_redirected_home(|_home| {
            let root = tempfile::tempdir().expect("tempdir");
            let error = execute_setup_ai(
                root.path(),
                None,
                false,
                "OPENAI_API_KEY".to_string(),
                false,
            )
            .expect_err("missing key should error when non-interactive");
            match error {
                KanbusError::IssueOperation(message) => {
                    assert!(message.contains("no key provided"));
                }
                other => panic!("unexpected error: {other:?}"),
            }
        });
    }

    #[test]
    #[serial_test::serial]
    fn setup_env_rejects_invalid_variable_name() {
        let _guard = setup_ai_env_guard();
        let root = tempfile::tempdir().expect("tempdir");
        let error = execute_setup_env(
            root.path(),
            "not-a-variable".to_string(),
            Some("x".to_string()),
            false,
            false,
        )
        .expect_err("invalid variable name should error");
        match error {
            KanbusError::IssueOperation(message) => {
                assert!(message.contains("invalid variable name: not-a-variable"));
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    #[serial_test::serial]
    fn setup_env_status_outside_project_reports_not_set() {
        let _guard = setup_ai_env_guard();
        with_redirected_home(|_home| {
            let root = tempfile::tempdir().expect("tempdir");
            let output = execute_setup_env(
                root.path(),
                "KANBUS_REALTIME_BROKER".to_string(),
                None,
                false,
                true,
            )
            .expect("status should succeed")
            .expect("status should produce output");
            assert!(output.contains("KANBUS_REALTIME_BROKER: not set"));
            assert!(output.contains("setup env KANBUS_REALTIME_BROKER"));
        });
    }

    #[test]
    #[serial_test::serial]
    fn setup_env_with_value_writes_congregation_file() {
        let _guard = setup_ai_env_guard();
        with_redirected_home(|home| {
            let root = tempfile::tempdir().expect("tempdir");
            let output = execute_setup_env(
                root.path(),
                "KANBUS_REALTIME_BROKER".to_string(),
                Some("mqtt://127.0.0.1:1883".to_string()),
                false,
                false,
            )
            .expect("setup should succeed")
            .expect("setup should produce output");
            assert!(output.contains("Saved KANBUS_REALTIME_BROKER to ~/.kanbus.env"));
            assert!(!output.contains("mqtt://127.0.0.1:1883"));

            let congregation_path = home.join(".kanbus.env");
            let contents = std::fs::read_to_string(&congregation_path).expect("read env file");
            assert!(contents.contains("KANBUS_REALTIME_BROKER=mqtt://127.0.0.1:1883"));
        });
    }

    #[test]
    #[serial_test::serial]
    fn setup_env_without_value_non_interactive_errors() {
        let _guard = setup_ai_env_guard();
        std::env::remove_var("KANBUS_FORCE_INTERACTIVE");
        with_redirected_home(|_home| {
            let root = tempfile::tempdir().expect("tempdir");
            let error = execute_setup_env(
                root.path(),
                "KANBUS_REALTIME_BROKER".to_string(),
                None,
                false,
                false,
            )
            .expect_err("missing value should error when non-interactive");
            match error {
                KanbusError::IssueOperation(message) => {
                    assert!(message.contains("no value provided"));
                }
                other => panic!("unexpected error: {other:?}"),
            }
        });
    }

    #[test]
    #[serial_test::serial]
    fn force_interactive_requires_exact_value_one() {
        let _guard = setup_ai_env_guard();
        let saved = std::env::var_os("KANBUS_FORCE_INTERACTIVE");

        // cargo test runs with non-TTY stdin/stdout, so only the env var
        // value determines the result here.
        std::env::set_var("KANBUS_FORCE_INTERACTIVE", "true");
        assert!(!terminal_is_interactive());
        std::env::set_var("KANBUS_FORCE_INTERACTIVE", "0");
        assert!(!terminal_is_interactive());
        std::env::set_var("KANBUS_FORCE_INTERACTIVE", "1");
        assert!(terminal_is_interactive());
        std::env::remove_var("KANBUS_FORCE_INTERACTIVE");
        assert!(!terminal_is_interactive());

        match saved {
            Some(value) => std::env::set_var("KANBUS_FORCE_INTERACTIVE", value),
            None => std::env::remove_var("KANBUS_FORCE_INTERACTIVE"),
        }
    }
}
