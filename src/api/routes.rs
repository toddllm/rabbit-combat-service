use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

use crate::combat::{CombatFormulas, DamageEvent, DamageType, HealEvent, HealType};

#[derive(Clone)]
pub struct AppState {}

pub fn create_router() -> Router {
    let state = AppState {};

    Router::new()
        .route("/health", get(health_check))
        .route("/combat/calculate-damage", post(calculate_damage))
        .route("/combat/calculate-heal", post(calculate_heal))
        .route("/combat/calculate-knockback", post(calculate_knockback))
        .with_state(state)
}

async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "combat-service",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

#[derive(Debug, Deserialize)]
struct CalculateDamageRequest {
    base_damage: f64,
    attacker_power: f64,
    defender_defense: f64,
    damage_type: DamageType,
    #[serde(default)]
    defender_resistances: HashMap<String, f64>,
    critical_chance: f64,
}

#[derive(Debug, Serialize)]
struct CalculateDamageResponse {
    damage: f64,
    is_critical: bool,
}

async fn calculate_damage(
    State(_state): State<AppState>,
    Json(req): Json<CalculateDamageRequest>,
) -> impl IntoResponse {
    let is_critical = CombatFormulas::is_critical_hit(req.critical_chance);

    let damage = CombatFormulas::calculate_damage(
        req.base_damage,
        req.attacker_power,
        req.defender_defense,
        &req.damage_type,
        &req.defender_resistances,
        is_critical,
    );

    Json(CalculateDamageResponse { damage, is_critical })
}

#[derive(Debug, Deserialize)]
struct CalculateHealRequest {
    base_heal: f64,
    lifesteal_percent: Option<f64>,
}

#[derive(Debug, Serialize)]
struct CalculateHealResponse {
    heal_amount: f64,
}

async fn calculate_heal(
    State(_state): State<AppState>,
    Json(req): Json<CalculateHealRequest>,
) -> impl IntoResponse {
    let heal_amount = if let Some(lifesteal) = req.lifesteal_percent {
        CombatFormulas::calculate_lifesteal(req.base_heal, lifesteal)
    } else {
        req.base_heal
    };

    Json(CalculateHealResponse { heal_amount })
}

#[derive(Debug, Deserialize)]
struct CalculateKnockbackRequest {
    base_power: f64,
    attacker_position: [f64; 3],
    target_position: [f64; 3],
}

#[derive(Debug, Serialize)]
struct CalculateKnockbackResponse {
    direction: [f64; 3],
    force: f64,
}

async fn calculate_knockback(
    State(_state): State<AppState>,
    Json(req): Json<CalculateKnockbackRequest>,
) -> impl IntoResponse {
    let (direction, force) = CombatFormulas::calculate_knockback(
        req.base_power,
        req.attacker_position,
        req.target_position,
    );

    Json(CalculateKnockbackResponse { direction, force })
}
