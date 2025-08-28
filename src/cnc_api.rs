use crate::config::Config;
use crate::models::{Alarm, Device, ResponseMessage};
use reqwest::Client;
use std::collections::HashMap;
use std::error::Error; // Keep this import

pub struct CncClient {
    config: Config,
    http_client: Client,
    token: Option<String>,
}

impl CncClient {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            http_client: Client::builder()
                .danger_accept_invalid_certs(true)
                .build()
                .unwrap(),
            token: None,
        }
    }

    // *** FIX: Update return type to be thread-safe ***
    pub async fn login(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        println!("🔐 Step 1: Requesting Ticket Granting Ticket (TGT)...");
        let ticket_url = format!("{}/crosswork/sso/v1/tickets", self.config.cnc_host);
        let params = [
            ("username", self.config.cnc_user.as_str()),
            ("password", self.config.cnc_pass.as_str()),
        ];
        let ticket_res = self.http_client.post(&ticket_url).form(&params).send().await?;
        if !ticket_res.status().is_success() {
            return Err(format!("Failed to get TGT: {}", ticket_res.status()).into());
        }
        let ticket_id = ticket_res.text().await?;
        println!("✅ TGT received successfully.");

        println!("🔐 Step 2: Exchanging TGT for JWT Token...");
        let token_url = format!("{}/crosswork/sso/v2/tickets/jwt", self.config.cnc_host);
        let mut form_payload = HashMap::new();
        form_payload.insert("tgt", ticket_id);
        form_payload.insert("service", format!("{}/app-dashboard", self.config.cnc_host));
        let token_res = self.http_client.post(&token_url).form(&form_payload).send().await?;
        if !token_res.status().is_success() {
            return Err(format!("Failed to get Token: {}", token_res.status()).into());
        }
        let jwt_token = token_res.text().await?;
        self.token = Some(jwt_token);
        println!("✅ Authentication successful.");
        Ok(())
    }

    // *** FIX: Update return type to be thread-safe ***
    async fn fetch_alarm_page(&self, start_index: i64, max_count: i64) -> Result<Vec<Alarm>, Box<dyn Error + Send + Sync>> {
        let token = self.token.as_ref().ok_or("Not logged in")?;
        let alarm_url = format!(
            "{}/crosswork/alarm/restconf/data/v2/rtm:alarm?startIndex={}&maxCount={}",
            self.config.cnc_host, start_index, max_count
        );
        let response = self.http_client.get(&alarm_url).bearer_auth(token).header("Accept", "application/json").send().await?;
        if !response.status().is_success() {
            return Err(format!("Failed to fetch alarm page: {}", response.status()).into());
        }
        let alarm_response = response.json::<ResponseMessage>().await?;
        Ok(alarm_response.response_message.data.alarm.unwrap_or_default())
    }

    // *** FIX: Update return type to be thread-safe ***
    pub async fn fetch_all_alarms(&self) -> Result<Vec<Alarm>, Box<dyn Error + Send + Sync>> {
        let mut all_alarms = Vec::new();
        let mut start_index = 0;
        let batch_size = 100;

        loop {
            println!("Fetching alarm batch starting at index {}...", start_index);
            let batch = self.fetch_alarm_page(start_index, batch_size).await?;
            if batch.is_empty() {
                break;
            }
            all_alarms.extend(batch);
            start_index += batch_size;
        }
        println!("✅ Fetched a total of {} alarms.", all_alarms.len());
        Ok(all_alarms)
    }
    
    // *** FIX: Update return type to be thread-safe ***
    pub async fn fetch_all_inventory(&self) -> Result<Vec<Device>, Box<dyn Error + Send + Sync>> {
        let token = self.token.as_ref().ok_or("Not logged in")?;
        println!("\n🔎 Fetching all inventory...");
        let inventory_url =
            format!("{}/crosswork/inventory/v1/networkelement/deepinventory/query", self.config.cnc_host);
        
        let response = self
            .http_client
            .get(&inventory_url)
            .bearer_auth(token)
            .header("Range", "items=0-1000")
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(format!("Failed to fetch inventory: {}", response.status()).into());
        }
        let devices: Vec<Device> = response.json().await?;
        println!("✅ Found {} devices.", devices.len());
        Ok(devices)
    }
}
