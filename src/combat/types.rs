use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

pub type EntityId = String;
pub type AbilityId = String;
pub type BuffId = String;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DamageType {
    Physical,
    Fire,
    Water,
    Shadow,
    Void,
    True, // Ignores resistances
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DamageEvent {
    pub event_id: String,
    pub source: EntityId,
    pub target: EntityId,
    pub amount: f64,
    pub damage_type: DamageType,
    pub is_critical: bool,
    pub was_blocked: bool,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealEvent {
    pub event_id: String,
    pub source: EntityId,
    pub target: EntityId,
    pub amount: f64,
    pub heal_type: HealType,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HealType {
    Direct,
    OverTime,
    Lifesteal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbilityCastRequest {
    pub player_id: EntityId,
    pub ability_id: AbilityId,
    pub target: Option<EntityId>,
    pub target_position: Option<Vector3>,
    pub direction: Option<Vector3>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbilityCastResult {
    pub success: bool,
    pub reason: Option<String>,
    pub effects: Vec<CombatEffect>,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombatEffect {
    #[serde(rename = "type")]
    pub effect_type: EffectType,
    pub target: EntityId,
    pub data: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EffectType {
    Damage,
    Heal,
    Buff,
    Debuff,
    Knockback,
    Stun,
    Teleport,
    Summon,
}

pub type Vector3 = [f64; 3];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityStats {
    pub health: f64,
    pub max_health: f64,
    pub energy: f64,
    pub max_energy: f64,
    pub attack_power: f64,
    pub defense: f64,
    pub critical_chance: f64,
    pub resistances: HashMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Buff {
    pub id: BuffId,
    pub name: String,
    #[serde(rename = "type")]
    pub buff_type: BuffType,
    pub effects: Vec<BuffEffect>,
    pub duration: f64,
    pub applied_at: i64,
    pub expires_at: i64,
    pub stacks: u32,
    pub max_stacks: u32,
    pub source: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BuffType {
    Buff,
    Debuff,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuffEffect {
    #[serde(rename = "type")]
    pub effect_type: String,
    pub parameters: serde_json::Value,
}

impl DamageEvent {
    pub fn new(
        source: EntityId,
        target: EntityId,
        amount: f64,
        damage_type: DamageType,
        is_critical: bool,
        was_blocked: bool,
    ) -> Self {
        Self {
            event_id: Uuid::new_v4().to_string(),
            source,
            target,
            amount,
            damage_type,
            is_critical,
            was_blocked,
            timestamp: chrono::Utc::now().timestamp_millis(),
        }
    }
}

impl HealEvent {
    pub fn new(source: EntityId, target: EntityId, amount: f64, heal_type: HealType) -> Self {
        Self {
            event_id: Uuid::new_v4().to_string(),
            source,
            target,
            amount,
            heal_type,
            timestamp: chrono::Utc::now().timestamp_millis(),
        }
    }
}
