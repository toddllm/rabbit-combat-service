use super::types::{DamageType, Vector3};
use rand::Rng;
use std::collections::HashMap;

/// Pure mathematical combat formulas
/// All functions are deterministic (except RNG) for fairness and testing

pub struct CombatFormulas;

impl CombatFormulas {
    /// Calculate damage dealt with all modifiers
    ///
    /// Formula: Base * (1 + AttackPower/100) * (1 - Defense/(Defense + 100)) * TypeMultiplier * CritMultiplier
    ///
    /// # Arguments
    /// * `base_damage` - Base damage value
    /// * `attacker_power` - Attack power stat
    /// * `defender_defense` - Defense stat
    /// * `damage_type` - Type of damage
    /// * `defender_resistances` - Resistance values by type
    /// * `is_critical` - Whether this is a critical hit
    ///
    /// # Returns
    /// Final damage value (floored to integer)
    pub fn calculate_damage(
        base_damage: f64,
        attacker_power: f64,
        defender_defense: f64,
        damage_type: &DamageType,
        defender_resistances: &HashMap<String, f64>,
        is_critical: bool,
    ) -> f64 {
        // Attack power multiplier (linear scaling)
        let attack_multiplier = 1.0 + (attacker_power / 100.0);

        // Defense reduction (diminishing returns)
        let defense_multiplier = 1.0 - (defender_defense / (defender_defense + 100.0));

        // Resistance multiplier
        let resistance_key = Self::damage_type_to_string(damage_type);
        let resistance = defender_resistances.get(&resistance_key).copied().unwrap_or(0.0);
        let resistance_multiplier = (1.0 - (resistance / 100.0)).max(0.0);

        // Critical hit multiplier
        let crit_multiplier = if is_critical { 2.0 } else { 1.0 };

        // True damage ignores defense and resistances
        let damage = match damage_type {
            DamageType::True => base_damage * attack_multiplier * crit_multiplier,
            _ => {
                base_damage
                    * attack_multiplier
                    * defense_multiplier
                    * resistance_multiplier
                    * crit_multiplier
            }
        };

        damage.floor()
    }

    /// Determine if an attack is a critical hit
    ///
    /// # Arguments
    /// * `critical_chance` - Crit chance percentage (0-100)
    ///
    /// # Returns
    /// `true` if critical hit, `false` otherwise
    pub fn is_critical_hit(critical_chance: f64) -> bool {
        let mut rng = rand::thread_rng();
        rng.gen::<f64>() * 100.0 < critical_chance
    }

    /// Determine if an attack was blocked
    ///
    /// # Arguments
    /// * `block_chance` - Block chance percentage (0-100)
    /// * `is_blocking` - Whether the defender is actively blocking
    ///
    /// # Returns
    /// `true` if blocked, `false` otherwise
    pub fn is_blocked(block_chance: f64, is_blocking: bool) -> bool {
        if !is_blocking {
            return false;
        }
        let mut rng = rand::thread_rng();
        rng.gen::<f64>() * 100.0 < block_chance
    }

    /// Calculate lifesteal healing
    ///
    /// # Arguments
    /// * `damage` - Damage dealt
    /// * `lifesteal_percent` - Lifesteal percentage (0-100)
    ///
    /// # Returns
    /// Healing amount
    pub fn calculate_lifesteal(damage: f64, lifesteal_percent: f64) -> f64 {
        (damage * (lifesteal_percent / 100.0)).floor()
    }

    /// Calculate knockback force and direction
    ///
    /// # Arguments
    /// * `base_power` - Base knockback power
    /// * `attacker_position` - Attacker's position [x, y, z]
    /// * `target_position` - Target's position [x, y, z]
    ///
    /// # Returns
    /// Tuple of (direction vector, force magnitude)
    pub fn calculate_knockback(
        base_power: f64,
        attacker_position: Vector3,
        target_position: Vector3,
    ) -> (Vector3, f64) {
        // Calculate direction vector
        let dx = target_position[0] - attacker_position[0];
        let dy = target_position[1] - attacker_position[1];
        let dz = target_position[2] - attacker_position[2];

        // Calculate magnitude
        let magnitude = (dx * dx + dy * dy + dz * dz).sqrt();

        // Normalize direction
        let direction = if magnitude > 0.0 {
            [dx / magnitude, dy / magnitude, dz / magnitude]
        } else {
            [0.0, 0.0, 1.0] // Default forward if positions are identical
        };

        (direction, base_power)
    }

    /// Calculate area-of-effect damage with distance falloff
    ///
    /// # Arguments
    /// * `base_damage` - Base damage at epicenter
    /// * `distance` - Distance from epicenter
    /// * `radius` - Maximum radius of effect
    ///
    /// # Returns
    /// Damage at given distance
    pub fn calculate_aoe_damage(base_damage: f64, distance: f64, radius: f64) -> f64 {
        if distance >= radius {
            return 0.0;
        }

        // Linear falloff: full damage at center, 0 at radius
        let falloff = 1.0 - (distance / radius);
        (base_damage * falloff).floor()
    }

    /// Calculate damage over time (DOT) per tick
    ///
    /// # Arguments
    /// * `total_damage` - Total damage over duration
    /// * `duration` - Duration in seconds
    /// * `tick_rate` - Ticks per second
    ///
    /// # Returns
    /// Damage per tick
    pub fn calculate_dot_damage(total_damage: f64, duration: f64, tick_rate: f64) -> f64 {
        let total_ticks = duration * tick_rate;
        if total_ticks <= 0.0 {
            return 0.0;
        }
        (total_damage / total_ticks).floor()
    }

    /// Calculate energy cost with modifiers
    ///
    /// # Arguments
    /// * `base_cost` - Base energy cost
    /// * `cost_reduction_percent` - Cost reduction (0-100)
    ///
    /// # Returns
    /// Final energy cost
    pub fn calculate_energy_cost(base_cost: f64, cost_reduction_percent: f64) -> f64 {
        let reduction = (base_cost * (cost_reduction_percent / 100.0)).floor();
        (base_cost - reduction).max(0.0)
    }

    /// Calculate cooldown with haste modifiers
    ///
    /// # Arguments
    /// * `base_cooldown` - Base cooldown in seconds
    /// * `haste_percent` - Haste percentage (0-100+)
    ///
    /// # Returns
    /// Modified cooldown
    pub fn calculate_cooldown(base_cooldown: f64, haste_percent: f64) -> f64 {
        let modifier = 1.0 / (1.0 + (haste_percent / 100.0));
        base_cooldown * modifier
    }

    /// Helper: Convert DamageType to string key
    fn damage_type_to_string(damage_type: &DamageType) -> String {
        match damage_type {
            DamageType::Physical => "physical".to_string(),
            DamageType::Fire => "fire".to_string(),
            DamageType::Water => "water".to_string(),
            DamageType::Shadow => "shadow".to_string(),
            DamageType::Void => "void".to_string(),
            DamageType::True => "true".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_damage() {
        let damage = CombatFormulas::calculate_damage(
            100.0,
            50.0,
            25.0,
            &DamageType::Physical,
            &HashMap::new(),
            false,
        );

        // Expected: 100 * 1.5 * (1 - 25/125) = 150 * 0.8 = 120
        assert_eq!(damage, 120.0);
    }

    #[test]
    fn test_critical_damage() {
        let damage = CombatFormulas::calculate_damage(
            100.0,
            50.0,
            25.0,
            &DamageType::Physical,
            &HashMap::new(),
            true,
        );

        // Expected: 120 * 2 = 240
        assert_eq!(damage, 240.0);
    }

    #[test]
    fn test_true_damage() {
        let damage = CombatFormulas::calculate_damage(
            100.0,
            50.0,
            1000.0, // High defense
            &DamageType::True,
            &HashMap::new(),
            false,
        );

        // True damage ignores defense: 100 * 1.5 = 150
        assert_eq!(damage, 150.0);
    }

    #[test]
    fn test_resistance() {
        let mut resistances = HashMap::new();
        resistances.insert("fire".to_string(), 50.0);

        let damage = CombatFormulas::calculate_damage(
            100.0,
            0.0,
            0.0,
            &DamageType::Fire,
            &resistances,
            false,
        );

        // Expected: 100 * 1.0 * 1.0 * 0.5 = 50
        assert_eq!(damage, 50.0);
    }

    #[test]
    fn test_lifesteal() {
        let heal = CombatFormulas::calculate_lifesteal(100.0, 20.0);
        assert_eq!(heal, 20.0);
    }

    #[test]
    fn test_aoe_damage_falloff() {
        let damage_center = CombatFormulas::calculate_aoe_damage(100.0, 0.0, 10.0);
        let damage_mid = CombatFormulas::calculate_aoe_damage(100.0, 5.0, 10.0);
        let damage_edge = CombatFormulas::calculate_aoe_damage(100.0, 10.0, 10.0);

        assert_eq!(damage_center, 100.0);
        assert_eq!(damage_mid, 50.0);
        assert_eq!(damage_edge, 0.0);
    }

    #[test]
    fn test_knockback_direction() {
        let attacker_pos = [0.0, 0.0, 0.0];
        let target_pos = [10.0, 0.0, 0.0];

        let (direction, force) = CombatFormulas::calculate_knockback(50.0, attacker_pos, target_pos);

        assert_eq!(direction, [1.0, 0.0, 0.0]); // Normalized to positive X
        assert_eq!(force, 50.0);
    }
}
