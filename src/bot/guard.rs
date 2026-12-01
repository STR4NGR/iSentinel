use teloxide::types::Message;
use crate::config::Config;

pub fn is_admin(msg: &Message, config: &Config) -> bool {
    msg.from
        .as_ref()
        .map(|u| u.id.0 == config.telegram_config().admin_id)
        .unwrap_or(false)
}