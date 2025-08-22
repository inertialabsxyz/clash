use bevy::prelude::*;

#[derive(Resource)]
pub struct GameTimer {
    pub elapsed: f32,
    pub match_duration: f32,
}

impl Default for GameTimer {
    fn default() -> Self {
        Self {
            elapsed: 0.0,
            match_duration: 180.0, // 3 minutes
        }
    }
}

#[derive(Resource)]
pub struct PlayerElixir {
    pub current: f32,
    pub max: f32,
    pub regen_rate: f32,
}

impl Default for PlayerElixir {
    fn default() -> Self {
        Self {
            current: 5.0,
            max: 10.0,
            regen_rate: 2.8, // 2.8 elixir per 2.8 seconds (1 per second)
        }
    }
}

#[derive(Resource)]
pub struct EnemyElixir {
    pub current: f32,
    pub max: f32,
    pub regen_rate: f32,
}

impl Default for EnemyElixir {
    fn default() -> Self {
        Self {
            current: 5.0,
            max: 10.0,
            regen_rate: 2.8,
        }
    }
}

#[derive(Resource)]
pub struct SelectedCard {
    pub card_type: Option<crate::components::CardType>,
    pub cost: Option<u32>,
}

impl Default for SelectedCard {
    fn default() -> Self {
        Self { 
            card_type: None,
            cost: None,
        }
    }
}

#[derive(Resource)]
pub struct ArenaSize {
    pub width: f32,
    pub height: f32,
}

impl Default for ArenaSize {
    fn default() -> Self {
        Self {
            width: 800.0,
            height: 600.0,
        }
    }
}