use crate::app_state::AppState;
use crate::models::{Alarm, Device, ApiPagination, PaginatedResponse, ApiResponseHeader};
use axum::{
    extract::{Query, State},
    Json,
};
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        get_active_alarms,
        get_all_devices,
    ),
    components(
        schemas(
            Alarm,
            Device,
            PaginatedResponse<Alarm>,
            PaginatedResponse<Device>,
            ApiResponseHeader,
            crate::models::AlarmIdentifier
        )
        // *** FIX: Removed the invalid `params` attribute from this section ***
    ),
    tags(
        (name = "CNC Integration API", description = "API for fetching data from Cisco Crosswork Network Controller")
    )
)]
pub struct ApiDoc;

/// Get active alarms from the cache with custom pagination.
#[utoipa::path(
    get,
    path = "/api/alarms",
    params(
        ApiPagination
    ),
    responses(
        (status = 200, description = "A paginated list of active alarms", body = PaginatedResponse<Alarm>)
    )
)]
pub async fn get_active_alarms(
    State(state): State<AppState>,
    Query(pagination): Query<ApiPagination>,
) -> Json<PaginatedResponse<Alarm>> {
    let alarms = state.alarm_cache.read().await;
    let total_alarms = alarms.len();

    let start_index = pagination.start_index.unwrap_or(0);
    let limit = pagination.limit.unwrap_or(100);

    let data = if limit == 0 {
        alarms.clone()
    } else {
        alarms.iter().skip(start_index).take(limit).cloned().collect()
    };

    let response = PaginatedResponse {
        header: ApiResponseHeader {
            start_index,
            count: data.len(),
            total: total_alarms,
        },
        data,
    };

    Json(response)
}


/// Get a list of all devices from the inventory cache with custom pagination.
#[utoipa::path(
    get,
    path = "/api/inventory/devices",
    params(
        ApiPagination
    ),
    responses(
        (status = 200, description = "A paginated list of all devices", body = PaginatedResponse<Device>)
    )
)]
pub async fn get_all_devices(
    State(state): State<AppState>,
    Query(pagination): Query<ApiPagination>,
) -> Json<PaginatedResponse<Device>> {
    let devices = state.device_cache.read().await;
    let total_devices = devices.len();

    let start_index = pagination.start_index.unwrap_or(0);
    let limit = pagination.limit.unwrap_or(100);

    let data = if limit == 0 {
        devices.clone()
    } else {
        devices.iter().skip(start_index).take(limit).cloned().collect()
    };

    let response = PaginatedResponse {
        header: ApiResponseHeader {
            start_index,
            count: data.len(),
            total: total_devices,
        },
        data,
    };

    Json(response)
}
