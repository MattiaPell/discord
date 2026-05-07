use crate::client::discord_client;

use std::collections::HashMap;

use discord_ipc_rust::models::send::commands::SentCommand;
use discord_ipc_rust::models::send::args::{Activity, SetActivityArgs};
use openaction::{Action, ActionUuid, Instance, OpenActionResult, async_trait};

pub struct SetActivityAction;
#[async_trait]
impl Action for SetActivityAction {
	const UUID: ActionUuid = "me.amankhanna.oadiscord.setactivity";
	type Settings = HashMap<String, String>;

	async fn key_up(
		&self,
		instance: &Instance,
		settings: &Self::Settings,
	) -> OpenActionResult<()> {
		let mut client_lock = discord_client().write().await;
		let Some(client) = client_lock.as_mut() else {
			log::error!("Discord client not initialized");
			instance.show_alert().await?;
			return Ok(());
		};

		let activity_type: i32 = settings
			.get("activity_type")
			.and_then(|v| v.parse().ok())
			.unwrap_or(0);
		let state = settings.get("state").cloned();
		let details = settings.get("details").cloned();

		let activity = Activity {
			activity_type: Some(activity_type),
			state,
			details,
			..Default::default()
		};

		match client
			.emit_command(&SentCommand::SetActivity(SetActivityArgs {
				pid: std::process::id() as i32,
				activity: Some(activity),
			}))
			.await
		{
			Ok(_) => {
				log::info!("Activity set successfully");
				instance.set_state(1).await?;
			}
			Err(e) => {
				log::error!("Failed to set activity: {}", e);
				instance.show_alert().await?;
			}
		}

		Ok(())
	}
}
