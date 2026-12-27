mod labels;
pub(in crate::features) use labels::{
    compact_id, docker_compose_project_key, docker_state_color,
    download_file_name_from_remote_path, format_ai_message_time,
    format_history_timestamp_ms, format_last_used_ms, format_permissions_octal, format_rate,
    format_uptime, non_empty_string, none_if_blank, normalize_startup_command,
    parse_telnet_enter_mode, recent_terminal_output, session_kind_label, short_id,
    trim_terminal_output_to, tunnel_endpoint, tunnel_mode, tunnel_name,
};

mod ai_history;
pub(in crate::features) use ai_history::group_ai_sessions_by_date;

pub(in crate::features) mod markdown;
pub(in crate::features) use markdown::extract_think_content;
