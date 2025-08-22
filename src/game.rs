use bevy::prelude::*;
use crate::{GameState, components::*, resources::*, systems::*};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<GameTimer>()
            .init_resource::<PlayerElixir>()
            .init_resource::<EnemyElixir>()
            .init_resource::<SelectedCard>()
            .init_resource::<ArenaSize>()
            .add_systems(OnEnter(GameState::Playing), setup_game)
            .add_systems(
                Update,
                (
                    elixir_regeneration_system,
                    unit_movement_system,
                    targeting_system,
                    combat_system,
                    death_system,
                    game_timer_system,
                    handle_card_selection,
                    handle_battlefield_click,
                    update_elixir_bar,
                    spawn_unit_system,
                ).run_if(in_state(GameState::Playing)),
            )
            .add_systems(OnExit(GameState::Playing), cleanup_game);
    }
}

#[derive(Component)]
struct GameEntity;

#[derive(Component)]
struct ElixirText;

fn setup_game(
    mut commands: Commands,
    arena_size: Res<ArenaSize>,
) {
    spawn_towers(&mut commands, &arena_size);
    spawn_ui(&mut commands);
}

fn spawn_towers(commands: &mut Commands, arena_size: &ArenaSize) {
    let tower_positions = [
        // Player towers
        (Vec3::new(0.0, -arena_size.height / 2.0 + 50.0, 0.0), Team::Player, TowerType::King),
        (Vec3::new(-150.0, -arena_size.height / 2.0 + 150.0, 0.0), Team::Player, TowerType::Princess),
        (Vec3::new(150.0, -arena_size.height / 2.0 + 150.0, 0.0), Team::Player, TowerType::Princess),
        // Enemy towers
        (Vec3::new(0.0, arena_size.height / 2.0 - 50.0, 0.0), Team::Enemy, TowerType::King),
        (Vec3::new(-150.0, arena_size.height / 2.0 - 150.0, 0.0), Team::Enemy, TowerType::Princess),
        (Vec3::new(150.0, arena_size.height / 2.0 - 150.0, 0.0), Team::Enemy, TowerType::Princess),
    ];
    
    for (position, team, tower_type) in tower_positions.iter() {
        let (health, size, color) = match tower_type {
            TowerType::King => (5000.0, 60.0, match team {
                Team::Player => Color::srgb(0.2, 0.2, 0.8),
                Team::Enemy => Color::srgb(0.8, 0.2, 0.2),
            }),
            TowerType::Princess => (3000.0, 45.0, match team {
                Team::Player => Color::srgb(0.3, 0.3, 0.9),
                Team::Enemy => Color::srgb(0.9, 0.3, 0.3),
            }),
        };
        
        commands.spawn((
            SpriteBundle {
                sprite: Sprite {
                    color,
                    custom_size: Some(Vec2::new(size, size)),
                    ..default()
                },
                transform: Transform::from_translation(*position),
                ..default()
            },
            Tower {
                health,
                max_health: health,
                team: *team,
                tower_type: *tower_type,
            },
            Health {
                current: health,
                max: health,
            },
            GameEntity,
        ));
    }
}

fn spawn_ui(commands: &mut Commands) {
    // Elixir bar UI
    commands.spawn((
        NodeBundle {
            style: Style {
                position_type: PositionType::Absolute,
                bottom: Val::Px(10.0),
                left: Val::Px(10.0),
                width: Val::Px(200.0),
                height: Val::Px(30.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                ..default()
            },
            background_color: BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.8)),
            ..default()
        },
        GameEntity,
    )).with_children(|parent| {
        parent.spawn((
            NodeBundle {
                style: Style {
                    width: Val::Percent(50.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                background_color: BackgroundColor(Color::srgb(0.5, 0.1, 0.8)),
                ..default()
            },
            ElixirBar {
                current: 5.0,
                max: 10.0,
                regen_rate: 2.8,
            },
        ));
        
        // Elixir text display
        parent.spawn((
            TextBundle::from_section(
                "5/10",
                TextStyle {
                    font_size: 18.0,
                    color: Color::WHITE,
                    ..default()
                },
            ).with_style(Style {
                margin: UiRect::left(Val::Px(10.0)),
                ..default()
            }),
            ElixirText,
        ));
    });
    
    // Card deck UI
    let card_types = vec![
        CardType::Knight,
        CardType::Archer,
        CardType::Giant,
        CardType::Fireball,
    ];
    
    commands.spawn((
        NodeBundle {
            style: Style {
                position_type: PositionType::Absolute,
                bottom: Val::Px(50.0),
                left: Val::Percent(50.0),
                width: Val::Px(320.0),
                height: Val::Px(80.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceEvenly,
                align_items: AlignItems::Center,
                margin: UiRect::left(Val::Px(-160.0)),
                ..default()
            },
            ..default()
        },
        GameEntity,
    )).with_children(|parent| {
        for card_type in card_types {
            let cost = match card_type {
                CardType::Knight => 3,
                CardType::Archer => 3,
                CardType::Giant => 5,
                CardType::Fireball => 4,
            };
            
            parent.spawn((
                ButtonBundle {
                    style: Style {
                        width: Val::Px(70.0),
                        height: Val::Px(70.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    background_color: BackgroundColor(Color::srgb(0.3, 0.3, 0.3)),
                    ..default()
                },
                Card {
                    cost,
                    card_type,
                },
            )).with_children(|child| {
                child.spawn(TextBundle::from_section(
                    format!("{}", cost),
                    TextStyle {
                        font_size: 20.0,
                        color: Color::WHITE,
                        ..default()
                    },
                ));
            });
        }
    });
}

fn handle_card_selection(
    mut interaction_query: Query<
        (&Interaction, &Card, &mut BackgroundColor),
        (Changed<Interaction>, With<Card>),
    >,
    mut selected_card: ResMut<SelectedCard>,
    player_elixir: Res<PlayerElixir>,
) {
    for (interaction, card, mut color) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                if player_elixir.current >= card.cost as f32 {
                    selected_card.card_type = Some(card.card_type.clone());
                    selected_card.cost = Some(card.cost);
                    *color = BackgroundColor(Color::srgb(0.6, 0.6, 0.2));
                    println!("Selected card: {:?} (cost: {})", card.card_type, card.cost);
                }
            }
            Interaction::Hovered => {
                if selected_card.card_type != Some(card.card_type.clone()) {
                    *color = BackgroundColor(Color::srgb(0.4, 0.4, 0.4));
                }
            }
            Interaction::None => {
                if selected_card.card_type != Some(card.card_type.clone()) {
                    *color = BackgroundColor(Color::srgb(0.3, 0.3, 0.3));
                }
            }
        }
    }
}

fn handle_battlefield_click(
    mut commands: Commands,
    mouse_button: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    mut selected_card: ResMut<SelectedCard>,
    mut player_elixir: ResMut<PlayerElixir>,
) {
    if !mouse_button.just_pressed(MouseButton::Left) {
        return;
    }
    
    let window = windows.single();
    let (camera, camera_transform) = camera_query.single();
    
    if let Some(cursor_position) = window.cursor_position() {
        if let Some(world_position) = camera
            .viewport_to_world_2d(camera_transform, cursor_position)
        {
            // Only spawn on player's side (bottom half)
            if world_position.y < 0.0 {
                if let (Some(card_type), Some(cost)) = (selected_card.card_type.clone(), selected_card.cost) {
                    if player_elixir.current >= cost as f32 {
                        spawn_unit_from_card(&mut commands, world_position, Team::Player, &card_type);
                        player_elixir.current -= cost as f32;
                        println!("Spawned {:?} at ({}, {})", card_type, world_position.x, world_position.y);
                        
                        // Clear selection after spawning
                        selected_card.card_type = None;
                        selected_card.cost = None;
                    }
                }
            }
        }
    }
}

fn update_elixir_bar(
    mut bar_query: Query<(&mut Style, &ElixirBar)>,
    mut text_query: Query<&mut Text, With<ElixirText>>,
    player_elixir: Res<PlayerElixir>,
) {
    for (mut style, _bar) in bar_query.iter_mut() {
        let percentage = (player_elixir.current / player_elixir.max) * 100.0;
        style.width = Val::Percent(percentage);
    }
    
    for mut text in text_query.iter_mut() {
        text.sections[0].value = format!("{:.0}/{:.0}", player_elixir.current, player_elixir.max);
    }
}

fn spawn_unit_from_card(commands: &mut Commands, position: Vec2, team: Team, card_type: &CardType) {
    let (health, damage, speed, range, size) = match card_type {
        CardType::Knight => (300.0, 50.0, 40.0, 50.0, 35.0),
        CardType::Archer => (150.0, 30.0, 60.0, 150.0, 25.0),
        CardType::Giant => (500.0, 80.0, 20.0, 50.0, 50.0),
        CardType::Fireball => (100.0, 100.0, 100.0, 200.0, 40.0), // Placeholder for spell
    };
    
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: match team {
                    Team::Player => match card_type {
                        CardType::Knight => Color::srgb(0.3, 0.3, 0.8),
                        CardType::Archer => Color::srgb(0.2, 0.5, 0.8),
                        CardType::Giant => Color::srgb(0.4, 0.2, 0.8),
                        CardType::Fireball => Color::srgb(0.8, 0.4, 0.2),
                    },
                    Team::Enemy => Color::srgb(0.8, 0.2, 0.2),
                },
                custom_size: Some(Vec2::new(size, size)),
                ..default()
            },
            transform: Transform::from_translation(position.extend(0.0)),
            ..default()
        },
        Unit {
            health,
            max_health: health,
            damage,
            attack_speed: 1.0,
            move_speed: speed,
            attack_range: range,
            team,
            target: None,
        },
        Health {
            current: health,
            max: health,
        },
        Damage {
            amount: damage,
            attack_speed: 1.0,
            last_attack: 0.0,
        },
        MovementSpeed(speed),
        AttackRange(range),
        GameEntity,
    ));
}

fn spawn_unit_at_position(commands: &mut Commands, position: Vec2, team: Team) {
    // Default unit spawn (used by AI)
    spawn_unit_from_card(commands, position, team, &CardType::Knight);
}

fn spawn_unit_system(
    mut commands: Commands,
    time: Res<Time>,
    mut enemy_elixir: ResMut<EnemyElixir>,
    arena_size: Res<ArenaSize>,
) {
    // Simple AI spawning for enemy
    static mut LAST_SPAWN: f32 = 0.0;
    
    unsafe {
        LAST_SPAWN += time.delta_seconds();
        
        if LAST_SPAWN > 3.0 && enemy_elixir.current >= 3.0 {
            let spawn_x = if rand::random::<bool>() { -150.0 } else { 150.0 };
            let spawn_position = Vec2::new(spawn_x, arena_size.height / 2.0 - 200.0);
            
            spawn_unit_at_position(&mut commands, spawn_position, Team::Enemy);
            enemy_elixir.current -= 3.0;
            LAST_SPAWN = 0.0;
        }
    }
}

fn cleanup_game(mut commands: Commands, game_entities: Query<Entity, With<GameEntity>>) {
    for entity in game_entities.iter() {
        commands.entity(entity).despawn_recursive();
    }
}