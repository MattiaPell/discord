use crate::client::discord_client;

use std::collections::HashMap;
use std::sync::atomic::Ordering::Relaxed;

use discord_ipc_rust::models::send::commands::{SentCommand, SetVoiceSettingsArgs};
use discord_ipc_rust::models::shared::voice::{VoiceSettingsInput, VoiceSettingsOutput};
use openaction::{Action, ActionUuid, Instance, OpenActionResult, async_trait};

async fn update_audio_devices(
	instance: &Instance,
	args: SetVoiceSettingsArgs,
	next_state: usize,
) -> OpenActionResult<()> {
	let mut client_lock = discord_client().write().await;
	let Some(client) = client_lock.as_mut() else {
		log::error!("Discord client not initialized");
		instance.show_alert().await?;
		return Ok(());
	};

	match client
		.emit_command(&SentCommand::SetVoiceSettings(args))
		.await
	{
		Ok(_) => {
			instance.set_state(next_state as u16).await?;
		}
		Err(e) => {
			log::error!("Failed to update audio devices: {}", e);
			instance.show_alert().await?;
		}
	}

	Ok(())
}

pub struct AudioDevicesAction;
#[async_trait]
impl Action for AudioDevicesAction {
	const UUID: ActionUuid = "me.amankhanna.oadiscord.audio-devices";
	type Settings = HashMap<String, String>;

	async fn key_up(
		&self,
		instance: &Instance,
		_settings: &Self::Settings,
	) -> OpenActionResult<()> {
		let current_state = instance.current_state_index.load(Relaxed);
		let new_state = current_state == 0;

		update_audio_devices(
			instance,
			SetVoiceSettingsArgs {
				input: if new_state {
					Some(VoiceSettingsInput {
						device_id: String::new(),
						volume: 100.0,
						available_devices: vec![],
					})
				} else {
					None
				},
				output: if new_state {
					Some(VoiceSettingsOutput {
						device_id: String::new(),
						volume: 100.0,
						available_devices: vec![],
					})
				} else {
					None
				},
				..Default::default()
			},
			if new_state { 1 } else { 0 },
		)
		.await
	}
}
