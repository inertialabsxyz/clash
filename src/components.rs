use bevy::prelude::*;

#[derive(Component)]
pub struct Tower {
    pub health: f32,
    pub max_health: f32,
    pub team: Team,
    pub tower_type: TowerType,
}

#[derive(Component)]
pub struct Unit {
    pub health: f32,
    pub max_health: f32,
    pub damage: f32,
    pub attack_speed: f32,
    pub move_speed: f32,
    pub attack_range: f32,
    pub team: Team,
    pub target: Option<Entity>,
}

#[derive(Component)]
pub struct Card {
    pub cost: u32,
    pub card_type: CardType,
}

#[derive(Component)]
pub struct Lane(pub LaneType);

#[derive(Component)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

#[derive(Component)]
pub struct Damage {
    pub amount: f32,
    pub attack_speed: f32,
    pub last_attack: f32,
}

#[derive(Component)]
pub struct MovementSpeed(pub f32);

#[derive(Component)]
pub struct AttackRange(pub f32);

#[derive(Component)]
pub struct ElixirBar {
    pub current: f32,
    pub max: f32,
    pub regen_rate: f32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub enum Team {
    Player,
    Enemy,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TowerType {
    King,
    Princess,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LaneType {
    Left,
    Right,
    Bridge,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CardType {
    Knight,
    Archer,
    Giant,
    Fireball,
}