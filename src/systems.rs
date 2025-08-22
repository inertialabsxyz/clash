use bevy::prelude::*;
use crate::components::*;
use crate::resources::*;

pub fn elixir_regeneration_system(
    time: Res<Time>,
    mut player_elixir: ResMut<PlayerElixir>,
    mut enemy_elixir: ResMut<EnemyElixir>,
) {
    let delta = time.delta_seconds();
    
    if player_elixir.current < player_elixir.max {
        player_elixir.current = (player_elixir.current + player_elixir.regen_rate * delta)
            .min(player_elixir.max);
    }
    
    if enemy_elixir.current < enemy_elixir.max {
        enemy_elixir.current = (enemy_elixir.current + enemy_elixir.regen_rate * delta)
            .min(enemy_elixir.max);
    }
}

pub fn unit_movement_system(
    time: Res<Time>,
    mut unit_query: Query<(&mut Transform, &Unit, &MovementSpeed), Without<Tower>>,
    tower_query: Query<(&Transform, &Tower), Without<Unit>>,
) {
    for (mut transform, unit, speed) in unit_query.iter_mut() {
        if unit.target.is_none() {
            let enemy_towers: Vec<_> = tower_query
                .iter()
                .filter(|(_, tower)| tower.team != unit.team)
                .collect();
            
            if let Some((closest_tower_transform, _)) = enemy_towers
                .iter()
                .min_by_key(|(tower_transform, _)| {
                    let distance = transform.translation.distance(tower_transform.translation);
                    distance as i32
                })
            {
                let direction = (closest_tower_transform.translation - transform.translation).normalize();
                transform.translation += direction * speed.0 * time.delta_seconds();
            }
        }
    }
}

pub fn targeting_system(
    mut unit_query: Query<(&Transform, &mut Unit, &AttackRange)>,
    targetable_query: Query<(Entity, &Transform, &Team), Or<(With<Unit>, With<Tower>)>>,
) {
    for (unit_transform, mut unit, range) in unit_query.iter_mut() {
        let mut closest_enemy: Option<(Entity, f32)> = None;
        
        for (entity, target_transform, target_team) in targetable_query.iter() {
            if *target_team == unit.team {
                continue;
            }
            
            let distance = unit_transform.translation.distance(target_transform.translation);
            
            if distance <= range.0 {
                if closest_enemy.is_none() || distance < closest_enemy.unwrap().1 {
                    closest_enemy = Some((entity, distance));
                }
            }
        }
        
        unit.target = closest_enemy.map(|(entity, _)| entity);
    }
}

pub fn combat_system(
    time: Res<Time>,
    mut unit_query: Query<(&mut Unit, &mut Damage)>,
    mut health_query: Query<&mut Health>,
) {
    for (unit, mut damage) in unit_query.iter_mut() {
        if let Some(target) = unit.target {
            damage.last_attack += time.delta_seconds();
            
            if damage.last_attack >= 1.0 / damage.attack_speed {
                if let Ok(mut target_health) = health_query.get_mut(target) {
                    target_health.current = (target_health.current - damage.amount).max(0.0);
                    damage.last_attack = 0.0;
                }
            }
        }
    }
}

pub fn death_system(
    mut commands: Commands,
    query: Query<(Entity, &Health)>,
) {
    for (entity, health) in query.iter() {
        if health.current <= 0.0 {
            commands.entity(entity).despawn_recursive();
        }
    }
}

pub fn game_timer_system(
    time: Res<Time>,
    mut timer: ResMut<GameTimer>,
    mut next_state: ResMut<NextState<crate::GameState>>,
) {
    timer.elapsed += time.delta_seconds();
    
    if timer.elapsed >= timer.match_duration {
        next_state.set(crate::GameState::GameOver);
    }
}