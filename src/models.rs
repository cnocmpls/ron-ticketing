use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

// --- Pagination Models for our API ---

/// Represents the pagination header in our API response.
#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApiResponseHeader {
    /// The starting index of the items returned in this batch.
    pub start_index: usize,
    /// The number of items returned in this batch.
    pub count: usize,
    /// The total number of items available in the cache.
    pub total: usize,
}

/// A generic container for a paginated API response from our service.
#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct PaginatedResponse<T> {
    /// Pagination details for this response.
    pub header: ApiResponseHeader,
    /// The list of data items for the current page.
    pub data: Vec<T>,
}

/// Defines the query parameters for our API's pagination.
#[derive(Deserialize, IntoParams)]
pub struct ApiPagination {
    /// The starting index for the data to be retrieved (0-based). Defaults to 0.
    pub start_index: Option<usize>,
    /// The maximum number of items to retrieve. Defaults to 100. Use 0 to retrieve all items.
    pub limit: Option<usize>,
}


// --- Fault/Alarm Models ---

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct AlarmIdentifier {
    // ... fields remain the same
    #[serde(rename = "alm.event-identifier")]
    pub event_identifier: i64,
    #[serde(rename = "alm.resource-object-ref")]
    pub resource_object_ref: String,
    #[serde(rename = "alm.probable-cause")]
    pub probable_cause: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct Alarm {
    // ... fields remain the same
    #[serde(rename = "alm.alarm-identifier")]
    pub alarm_identifier: AlarmIdentifier,
    #[serde(rename = "alm.uuid")]
    pub uuid: String,
    #[serde(rename = "alm.perceived-severity")]
    pub perceived_severity: String,
    #[serde(rename = "alm.description")]
    pub description: String,
    #[serde(rename = "alm.category")]
    pub category: String,
    #[serde(rename = "alm.source-object-ref")]
    pub source_object_ref: String,
    #[serde(rename = "alm.source-object-name")]
    pub source_object_name: Option<String>,
    #[serde(rename = "alm.node-ref")]
    pub node_ref: String,
    #[serde(rename = "alm.business-key")]
    pub business_key: Option<String>,
    #[serde(rename = "alm.cause-type")]
    pub cause_type: String,
    #[serde(rename = "alm.ack-state")]
    pub ack_state: String,
    #[serde(rename = "alm.remote-interface-ip-address")]
    pub remote_interface_ip_address: Option<String>,
    #[serde(rename = "alm.system-received-time-iso8601")]
    pub system_received_time: String,
    #[serde(rename = "alm.system-update-time-iso8601")]
    pub system_update_time: String,
    #[serde(rename = "alm.probable-cause")]
    pub probable_cause: String,
    #[serde(rename = "alm.service-impacting")]
    pub service_impacting: String,
}

// --- Inventory Model ---

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    // ... fields remain the same
    pub device_name: String,
    pub device_address: String,
    pub product_family: String,
    pub software_version: Option<String>,
    pub inventory_collection_status: String,
    pub serial_number: Option<String>,
    #[serde(rename = "neID")]
    pub ne_id: String,
}

// --- Wrapper Structs for Parsing CNC Responses (Internal) ---

#[derive(Deserialize, Debug)]
pub struct CncHeader {
    #[serde(rename = "com.firstIndex")]
    pub first_index: i64,
    #[serde(rename = "com.lastIndex")]
    pub last_index: i64,
}

#[derive(Deserialize, Debug)]
pub struct AlarmData {
    #[serde(rename = "alm.alarm")]
    pub alarm: Option<Vec<Alarm>>,
}

#[derive(Deserialize, Debug)]
pub struct DataWrapper {
    #[serde(rename = "com.header")]
    pub header: CncHeader,
    #[serde(rename = "com.data")]
    pub data: AlarmData,
}

#[derive(Deserialize, Debug)]
pub struct ResponseMessage {
    #[serde(rename = "com.response-message")]
    pub response_message: DataWrapper,
}
