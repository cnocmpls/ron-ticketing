use crate::cnc_api::CncClient;
use crate::models::{Alarm, Device};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Holds the shared state for the application, including the CNC client and cached data.
#[derive(Clone)]
pub struct AppState {
    /// The client for interacting with the CNC API.
    pub cnc_client: Arc<RwLock<CncClient>>,
    /// An in-memory cache of all alarms fetched from the CNC.
    pub alarm_cache: Arc<RwLock<Vec<Alarm>>>,
    /// An in-memory cache of all devices fetched from the CNC.
    pub device_cache: Arc<RwLock<Vec<Device>>>,
}
