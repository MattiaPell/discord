use crate::client::discord_client;

use std::collections::HashMap;

use discord_ipc_rust::models::send::commands::{SentCommand, SetUserVoiceSettingsArgs};
use openaction::{Action, ActionUuid, Instance, OpenActionResult, async_trait};

async fn update_user_volume(
	instance: &Instance,
	args: SetUserVoiceSettingsArgs,
	next_state: usize,
) -> OpenActionResult<()> {
	let mut client_lock = discord_client().write().await;
	let Some(client) = client_lock.as_mut() else {
		log::error!("Discord client not initialized");
		instance.show_alert().await?;
		return Ok(());
	};

	match client
		.emit_command(&SentCommand::SetUserVoiceSettings(args))
		.await
	{
		Ok(_) => {
			instance.set_state(next_state as u16).await?;
		}
		Err(e) => {
			log::error!("Failed to update user volume: {}", e);
			instance.show_alert().await?;
		}
	}

	Ok(())
}

pub struct UserVolumeAction;
#[async_trait]
impl Action for UserVolumeAction {
	const UUID: ActionUuid = "me.amankhanna.oadiscord.uservolume";
	type Settings = HashMap<String, String>;

	async fn key_up(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
		let current_state = instance
			.current_state_index
			.load(std::sync::atomic::Ordering::Relaxed);
		let new_mute = current_state == 0;

		let user_id = settings.get("user_id").cloned().unwrap_or_default();
		let volume = settings
			.get("volume")
			.and_then(|v| v.parse::<f32>().ok())
			.map(|v| (v * 100.0) as i32);

		update_user_volume(
			instance,
			SetUserVoiceSettingsArgs {
				user_id,
				mute: Some(new_mute),
				volume: volume.map(|v| v as i32),
				pan: None,
			},
			if new_mute { 1 } else { 0 },
		)
		.await
	}
}
