use reqwest::Client;
use serde::Serialize;
use std::env;

#[derive(Serialize)]
struct SendMessageRequest {
    #[serde(rename = "To")]
    to: String,
    #[serde(rename = "From")]
    from: String,
    #[serde(rename = "Body")]
    body: String,
}

pub struct TwilioClient {
    account_sid: String,
    auth_token: String,
    from_number: String,
    to_number: String,
    http_client: Client,
}

impl TwilioClient {
    pub fn from_env() -> Result<Self, String> {
        let account_sid =
            env::var("TWILIO_ACCOUNT_SID").map_err(|_| "TWILIO_ACCOUNT_SID not set".to_string())?;
        let auth_token =
            env::var("TWILIO_AUTH_TOKEN").map_err(|_| "TWILIO_AUTH_TOKEN not set".to_string())?;
        let from_number = env::var("TWILIO_PHONE_NUMBER")
            .map_err(|_| "TWILIO_PHONE_NUMBER not set".to_string())?;
        let to_number =
            env::var("ALERT_PHONE_NUMBER").map_err(|_| "ALERT_PHONE_NUMBER not set".to_string())?;

        Ok(Self {
            account_sid,
            auth_token,
            from_number,
            to_number,
            http_client: Client::new(),
        })
    }

    pub async fn send_sms(&self, message: String) -> Result<(), String> {
        let url = format!(
            "https://api.twilio.com/2010-04-01/Accounts/{}/Messages.json",
            self.account_sid
        );

        let request_body = SendMessageRequest {
            to: self.to_number.clone(),
            from: self.from_number.clone(),
            body: message,
        };

        let response = self
            .http_client
            .post(&url)
            .basic_auth(&self.account_sid, Some(&self.auth_token))
            .form(&request_body)
            .send()
            .await
            .map_err(|e| format!("Failed to send SMS: {}", e))?;

        if response.status().is_success() {
            Ok(())
        } else {
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            Err(format!("Twilio API error: {}", error_text))
        }
    }
}

pub fn format_call_scheduled_alert(
    tx_hash: String,
    target: String,
    value: String,
    delay: u64,
    network: &str,
) -> String {
    let etherscan_url = match network {
        "ethereum" => format!("https://etherscan.io/tx/{}", tx_hash),
        "sepolia" => format!("https://sepolia.etherscan.io/tx/{}", tx_hash),
        _ => format!("https://etherscan.io/tx/{}", tx_hash),
    };

    let delay_hours = delay as f64 / 3600.0;

    format!(
        "🚨 TimelockController Alert!\n\nFunction: CallScheduled\n\nTarget: {}\nValue: {} ETH\nDelay: {} seconds ({:.2} hours)\n\nTransaction: {}",
        target, value, delay, delay_hours, etherscan_url
    )
}

pub fn format_min_delay_change_alert(
    tx_hash: String,
    old_duration: u64,
    new_duration: u64,
    network: &str,
) -> String {
    let etherscan_url = match network {
        "ethereum" => format!("https://etherscan.io/tx/{}", tx_hash),
        "sepolia" => format!("https://sepolia.etherscan.io/tx/{}", tx_hash),
        _ => format!("https://etherscan.io/tx/{}", tx_hash),
    };

    let old_hours = old_duration as f64 / 3600.0;
    let new_hours = new_duration as f64 / 3600.0;

    format!(
        "🚨 TimelockController Alert!\n\nFunction: MinDelayChange\n\nOld Delay: {} seconds ({:.2} hours)\nNew Delay: {} seconds ({:.2} hours)\n\nTransaction: {}",
        old_duration, old_hours, new_duration, new_hours, etherscan_url
    )
}
