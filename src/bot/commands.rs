use std::str::FromStr;
use teloxide::{ prelude::*, utils::command::BotCommands };
use crate::{ config::Config, bot::guard };
use crate::providers::{ self, ProviderInfo };

#[derive(Clone, Debug)]
pub enum VPSAction { Deploy, Status, Info }
impl FromStr for VPSAction {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "deploy" => Ok(Self::Deploy),
            "status" => Ok(Self::Status),
            "info" => Ok(Self::Info),
            "" => Err("no subcommand given".into()),
            other => Err(format!("unknown subcommand: {other}")),
        }
    }
}

#[derive(Clone, Debug)]
pub enum CheckpointAction { SetDNS(String), Info }
impl FromStr for CheckpointAction {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if let Some(ip) = s.strip_prefix("setdns ") {
            return Ok(CheckpointAction::SetDNS(ip.trim().to_string()));
        }
        match s {
            "info" => Ok(Self::Info),
            "" => Err("no subcommand given".into()),
            other => Err(format!("unknown subcommand: {other}")),
        }
    }
}

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "veil commands:")]
pub enum Command {
    #[command(description = "show this help text", rename = "?")]
    Help,
    #[command(description = "inbound vps: /inbound deploy | status | info")]
    Inbound(VPSAction),
    #[command(description = "outbound vps: /outbound deploy | status | info")]
    Outbound(VPSAction),
    #[command(description = "checkpoint (dns): /checkpoint setdns 1.2.3.4 | info")]
    Checkpoint(CheckpointAction),
}

pub async fn handle(
    bot: Bot,
    msg: Message,
    cmd: Command,
    cfg: Config,
) -> ResponseResult<()> {
    if !guard::is_admin(&msg, &cfg) {
        bot.send_message(msg.chat.id, "⛔ unauthorized").await?;
        return Ok(());
    }

    match cmd {
        Command::Help => {
            bot.send_message(msg.chat.id,
                             "/inbound  deploy | status | info\n\
                                   /outbound deploy | status | info\n\
                                   /checkpoint setdns 1.2.3.4 | info").await?;
        }
        Command::Inbound(action) => {
            let provider = match providers::build_inbound(&cfg) {
                Ok(provider) => provider,
                Err(e) => {
                    tracing::error!("failed to build inbound provider: {:#}", e);

                    bot.send_message(
                        msg.chat.id,
                        format!("❌ failed to initialize provider: {}", e),
                    ).await?;

                    return Ok(());
                }
            };
            let notify_bot = bot.clone();
            let admin_chat_id = msg.chat.id;
            let is_deploy = matches!(action, VPSAction::Deploy);
            run_vps_action(&bot, &msg, action, provider.as_ref()).await?;

            if is_deploy {
                let provider = provider;
                tokio::spawn(async move {
                    match provider.wait_until_active(
                        std::time::Duration::from_secs(30),
                        std::time::Duration::from_secs(30 * 60),
                    ).await {
                        Ok(text) => {
                            if let Err(e) = notify_bot
                                .send_message(admin_chat_id, text)
                                .await
                            {
                                tracing::error!(
                                    "Failed to notify admin: {}",e);
                            }
                        }
                        Err(e) => {
                            tracing::error!(
                                "VPS activation monitoring failed: {}", e
                            );

                            let _ = notify_bot
                                .send_message(
                                    admin_chat_id,
                                    format!("❌ VPS activation timeout/error:\n{}", e)
                                ).await;
                        }
                    }
                });
            }
        }
        Command::Outbound(action) => {
            todo!()
        }
        Command::Checkpoint(action) => {
            todo!()
        }
    }

    Ok(())
}

async fn run_vps_action(
    bot: &Bot,
    msg: &Message,
    action: VPSAction,
    provider: &dyn providers::VPSProvider,
) -> ResponseResult<()> {
    match action {
        VPSAction::Deploy => {
            bot.send_message(msg.chat.id, "⏳ deploying...").await?;
            match provider.deploy().await {
                Ok(text) => { bot.send_message(msg.chat.id, text).await?; }
                Err(e) => { bot.send_message(msg.chat.id, format!("❌ {e}")).await?; }
            }
        }
        VPSAction::Status => {
            bot.send_message(
                msg.chat.id,
                "🔍 Checking VPS status..."
            ).await?;

            match provider.status().await {
                Ok(text) => {
                    bot.send_message(msg.chat.id, text).await?;
                }
                Err(e) => {
                    bot.send_message(
                        msg.chat.id,
                        format!("❌ Failed to get VPS status:\n{}", e)
                    ).await?;
                }
            }
        }

        VPSAction::Info => {
            match provider.info().await {
                Ok(info) => {
                    bot.send_message(msg.chat.id, info.text).await?;
                }
                Err(e) => {
                    bot.send_message(
                        msg.chat.id,
                        format!("❌ Failed to get VPS info:\n{}", e)
                    ).await?;
                }
            }
        }
    }

    Ok(())
}
