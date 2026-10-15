use crate::error_code::invalid_request;
use codex_app_server_protocol::JSONRPCErrorError;
use codex_protocol::config_types::ApprovalsReviewer;
use codex_protocol::models::ActivePermissionProfile;
use codex_protocol::models::PermissionProfile;
use codex_protocol::protocol::AskForApproval;
use codex_protocol::protocol::EventMsg;
use codex_rollout::RolloutItem;
use codex_utils_absolute_path::AbsolutePathBuf;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct PersistedResumeSettings {
    pub(super) approval_policy: AskForApproval,
    pub(super) approvals_reviewer: Option<ApprovalsReviewer>,
    pub(super) active_permission_profile: Option<ActivePermissionProfile>,
    pub(super) permission_profile: PermissionProfile,
    pub(super) cwd: AbsolutePathBuf,
    pub(super) workspace_roots: Vec<AbsolutePathBuf>,
}

pub(super) fn latest_persisted_resume_settings(
    history: &[RolloutItem],
) -> Option<PersistedResumeSettings> {
    history
        .iter()
        .enumerate()
        .rev()
        .find_map(|(index, item)| match item {
            RolloutItem::TurnContext(turn_context) => Some(PersistedResumeSettings {
                approval_policy: turn_context.approval_policy,
                approvals_reviewer: turn_context.approvals_reviewer.or_else(|| {
                    history[..index].iter().rev().find_map(|item| match item {
                        RolloutItem::TurnContext(turn_context) => turn_context.approvals_reviewer,
                        RolloutItem::EventMsg(EventMsg::ThreadSettingsApplied(event)) => {
                            Some(event.thread_settings.approvals_reviewer)
                        }
                        _ => None,
                    })
                }),
                active_permission_profile: turn_context.active_permission_profile.clone(),
                permission_profile: turn_context.permission_profile(),
                cwd: turn_context.cwd.clone(),
                workspace_roots: turn_context
                    .workspace_roots
                    .clone()
                    .unwrap_or_else(|| vec![turn_context.cwd.clone()]),
            }),
            RolloutItem::EventMsg(EventMsg::ThreadSettingsApplied(event)) => {
                Some(PersistedResumeSettings {
                    approval_policy: event.thread_settings.approval_policy,
                    approvals_reviewer: Some(event.thread_settings.approvals_reviewer),
                    active_permission_profile: event
                        .thread_settings
                        .active_permission_profile
                        .clone(),
                    permission_profile: event.thread_settings.permission_profile.clone(),
                    cwd: event.thread_settings.cwd.clone(),
                    workspace_roots: event
                        .thread_settings
                        .runtime_workspace_roots
                        .clone()
                        .unwrap_or_else(|| vec![event.thread_settings.cwd.clone()]),
                })
            }
            _ => None,
        })
}

pub(super) fn resume_permissions_unavailable() -> JSONRPCErrorError {
    JSONRPCErrorError {
        data: Some(serde_json::json!({"reason": "resume_permissions_unavailable"})),
        ..invalid_request(
            "Saved permissions cannot be restored under current configuration. Choose an explicit permissions profile and retry thread/resume.",
        )
    }
}

#[cfg(test)]
#[path = "persisted_resume_settings_tests.rs"]
mod tests;
