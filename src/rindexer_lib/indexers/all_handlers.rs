use super::strata::timelock_controller::timelock_controller_handlers;
use rindexer::event::callback_registry::EventCallbackRegistry;
use std::path::PathBuf;

pub async fn register_all_handlers(manifest_path: &PathBuf) -> EventCallbackRegistry {
    let mut registry = EventCallbackRegistry::new();
    timelock_controller_handlers(manifest_path, &mut registry).await;
    registry
}
