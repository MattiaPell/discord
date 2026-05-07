use crate::client::discord_client;

use std::collections::HashMap;
use std::sync::atomic::Ordering::Relaxed;

use discord_ipc_rust::models::send::commands::{SelectVoiceChannelArgs, SentCommand};
use openaction::{Action, ActionUuid, Instance, OpenActionResult, async_trait};

async fn update_voice_channel(
	instance: &Instance,
	args: SelectVoiceChannelArgs,
	next_state: usize,
) -> OpenActionResult<()> {
	let mut client_lock = discord_client().write().await;
	let Some(client) = client_lock.as_mut() else {
		log::error!("Discord client not initialized");
		instance.show_alert().await?;
		return Ok(());
	};

	match client
		.emit_command(&SentCommand::SelectVoiceChannel(args))
		.await
	{
		Ok(_) => {
			instance.set_state(next_state as u16).await?;
		}
		Err(e) => {
			log::error!("Failed to update voice channel: {}", e);
			instance.show_alert().await?;
		}
	}

	Ok(())
}

pub struct VoiceChannelAction;
#[async_trait]
impl Action for VoiceChannelAction {
	const UUID: ActionUuid = "me.amankhanna.oadiscord.voicechannel";
	type Settings = HashMap<String, String>;

	async fn key_up(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
		let current_state = instance.current_state_index.load(Relaxed);
		let channel_id = settings.get("channel_id").cloned();

		update_voice_channel(
			instance,
			SelectVoiceChannelArgs {
				channel_id: if current_state == 0 { channel_id } else { None },
				timeout: None,
				force: None,
				navigate: None,
			},
			if current_state == 0 { 1 } else { 0 },
		)
		.await
	}
}
