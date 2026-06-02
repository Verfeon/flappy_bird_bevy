use bevy::prelude::*;
use crate::*;
use crate::ai::TrainingState;

#[derive(Component)]
pub struct PlayButton;

#[derive(Component)]
pub struct AIButton;

#[derive(Component)]
pub struct TrainButton;

#[derive(Component)]
pub struct MenuUI;

#[derive(Component)]
pub struct GameCamera;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .insert_resource(GameMode::Human)
            .init_resource::<TrainingState>()
            .add_systems(OnEnter(GameState::Menu), setup_menu)
            .add_systems(Update, button_interaction.run_if(in_state(GameState::Menu)))
            .add_systems(OnExit(GameState::Menu), cleanup_menu);
    }
}

fn setup_menu(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.15, 0.15, 0.15, 0.5)),
            MenuUI,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("FLAPPY BIRD"),
                TextFont {
                    font_size: 80.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 1.0, 1.0)),
            ));

            // Buttons container
            parent
                .spawn(Node {
                    width: Val::Auto,
                    height: Val::Auto,
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(20.0),
                    margin: UiRect::top(Val::Px(40.0)),
                    ..default()
                })
                .with_children(|parent| {
                    // PLAY button (Human)
                    parent.spawn((
                            Button,
                            Node {
                                width: Val::Px(180.0),
                                height: Val::Px(60.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.2, 0.7, 0.2)),
                            PlayButton,
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new("PLAY"),
                                TextFont {
                                    font_size: 40.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(1.0, 1.0, 1.0)),
                            ));
                        });

                    // AI button
                    parent.spawn((
                            Button,
                            Node {
                                width: Val::Px(180.0),
                                height: Val::Px(60.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.2, 0.5, 0.8)),
                            AIButton,
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new("AI PLAY"),
                                TextFont {
                                    font_size: 40.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(1.0, 1.0, 1.0)),
                            ));
                        });

                    // TRAIN button
                    parent.spawn((
                            Button,
                            Node {
                                width: Val::Px(180.0),
                                height: Val::Px(60.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.8, 0.5, 0.2)),
                            TrainButton,
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new("TRAIN AI"),
                                TextFont {
                                    font_size: 40.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(1.0, 1.0, 1.0)),
                            ));
                        });
                });
        });
}

fn button_interaction(
    mut play_interaction_query: Query<&Interaction, (Changed<Interaction>, With<PlayButton>)>,
    mut ai_interaction_query: Query<&Interaction, (Changed<Interaction>, With<AIButton>)>,
    mut train_interaction_query: Query<&Interaction, (Changed<Interaction>, With<TrainButton>)>,
    mut game_state: ResMut<NextState<GameState>>,
    mut game_mode: ResMut<GameMode>,
    mut training_state: ResMut<TrainingState>,
) {
    for interaction in &mut play_interaction_query {
        if *interaction == Interaction::Pressed {
            *game_mode = GameMode::Human;
            game_state.set(GameState::Playing);
        }
    }

    for interaction in &mut ai_interaction_query {
        if *interaction == Interaction::Pressed {
            *game_mode = GameMode::AI;
            game_state.set(GameState::Playing);
        }
    }

    for interaction in &mut train_interaction_query {
        if *interaction == Interaction::Pressed {
            *game_mode = GameMode::Training;
            *training_state = TrainingState::default();
            println!("current episode : {}", training_state.current_episode);
            game_state.set(GameState::Training);
        }
    }
}

fn cleanup_menu(mut commands: Commands, query: Query<Entity, With<MenuUI>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}
