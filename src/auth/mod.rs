use serde_json::{Value, json};

use crate::constants::{network, timing};
use crate::logging::{Direction, Logger, TransportKind};
use crate::models::AuthInput;

const PLAYFAB_STEAM_LOGIN_URL: &str = "https://11ef5c.playfabapi.com/Client/LoginWithSteam";

#[derive(Debug, Clone)]
pub struct ResolvedAuth {
    pub jwt: String,
    pub device_id: String,
}

pub async fn resolve_auth(
    auth: AuthInput,
    logger: Logger,
    session_id: String,
) -> Result<ResolvedAuth, String> {
    match auth {
        AuthInput::Jwt { jwt, device_id } => Ok(ResolvedAuth {
            jwt,
            device_id: device_id.unwrap_or_else(|| network::DEFAULT_DEVICE_ID.to_string()),
        }),
        AuthInput::AndroidDevice { device_id } => {
            let device_id = normalize_or_generate_device_id(device_id);
            let ticket =
                playfab_android_login(device_id.clone(), logger.clone(), session_id.clone())
                    .await?;
            let jwt = exchange_ticket(ticket, logger, session_id).await?;
            Ok(ResolvedAuth { jwt, device_id })
        }
        AuthInput::EmailPassword {
            email,
            password,
            device_id,
        } => {
            let device_id = device_id.unwrap_or_else(|| network::DEFAULT_DEVICE_ID.to_string());
            let ticket =
                playfab_email_login(email, password, logger.clone(), session_id.clone()).await?;
            let jwt = exchange_ticket(ticket, logger, session_id).await?;
            Ok(ResolvedAuth { jwt, device_id })
        }
        AuthInput::SteamTicket {
            steam_ticket,
            device_id,
        } => {
            let device_id = device_id.unwrap_or_else(|| network::DEFAULT_DEVICE_ID.to_string());
            let ticket =
                playfab_steam_login(steam_ticket, logger.clone(), session_id.clone()).await?;
            let jwt = exchange_ticket(ticket, logger, session_id).await?;
            Ok(ResolvedAuth { jwt, device_id })
        }
    }
}

async fn playfab_steam_login(
    steam_ticket: String,
    logger: Logger,
    session_id: String,
) -> Result<String, String> {
    let body = json!({
        "CreateAccount": false,
        "SteamTicket": steam_ticket.trim(),
        "TitleId": network::PLAYFAB_TITLE_ID,
    });
    let json = post_json(
        PLAYFAB_STEAM_LOGIN_URL,
        body,
        Vec::new(),
        logger,
        session_id,
    )
    .await?;
    extract_ticket(json)
}
