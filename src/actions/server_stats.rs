use crate::client::discord_client;

use std::collections::HashMap;
use std::sync::atomic::Ordering::Relaxed;

use discord_ipc_rust::models::send::commands::{GetGuildArgs, SentCommand};
use openaction::{Action, ActionUuid, Instance, OpenActionResult, async_trait};

pub struct ServerStatsAction;
#[async_trait]
impl Action for ServerStatsAction {
	const UUID: ActionUuid = "me.amankhanna.oadiscord.serverstats";
	type Settings = HashMap<String, String>;

	async fn key_up(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
		let current_state = instance.current_state_index.load(Relaxed);
		let new_state = current_state == 0;

		let guild_id = settings.get("guild_id").cloned();

		if new_state {
			if let Some(guild_id) = guild_id {
				let mut client_lock = discord_client().write().await;
				let Some(client) = client_lock.as_mut() else {
					log::error!("Discord client not initialized");
					instance.show_alert().await?;
					return Ok(());
				};

				match client
					.emit_command(&SentCommand::GetGuild(GetGuildArgs {
						guild_id,
						timeout: None,
					}))
					.await
				{
					Ok(_) => {
						log::info!("Server stats retrieved");
						instance.set_state(1).await?;
					}
					Err(e) => {
						log::error!("Failed to get server stats: {}", e);
						instance.show_alert().await?;
					}
				}
			} else {
				log::error!("No guild_id provided");
				instance.show_alert().await?;
			}
		} else {
			instance.set_state(0).await?;
		}

		Ok(())
	}
}
