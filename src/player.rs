use bevy::prelude::*;
use crate::*;
use crate::ai::{AIAgent, AIGameState, QAgent};
use crate::pipe::Pipe;
use bevy::time::common_conditions::on_timer;
use std::time::Duration;

pub const PLAYER_SIZE: f32 = 25.;
const JUMP_FORCE: f32 = 250.;

#[derive(Event)]
struct Jump;

#[derive(Component)]
#[require(Gravity(500.), Velocity)]
pub struct Player;

#[derive(Component)]
struct Gravity(f32);

#[derive(Component, Default)]
pub struct Velocity(pub f32);

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Playing), load_player.pipe(spawn_player));
        app.add_systems(OnEnter(GameState::Training), load_player.pipe(spawn_player_with_ai));
        app.add_systems(Update, (controls, enforce_bird_direction).run_if(in_state(GameState::Playing).or(in_state(GameState::Training))));
        app.add_systems(Update, 
            ai_controls.run_if(
                on_timer(Duration::from_millis(50)).
                and(resource_exists_and_equals::<GameMode>(GameMode::AI).or(resource_exists_and_equals::<GameMode>(GameMode::Training)))));
        app.add_systems(FixedUpdate, (gravity, check_in_bounds).run_if(in_state(GameState::Playing).or(in_state(GameState::Training))));
        app.add_observer(respawn_on_endgame);
        app.add_observer(jump);
    }
}

fn load_player(
    asset_server: Res<AssetServer>,
    game_mode: Res<GameMode>
) -> (Sprite, Option<QAgent>) {
    let sprite = Sprite {
        custom_size: Some(Vec2::splat(PLAYER_SIZE)),
        image: asset_server.load("bevy-bird.png"),
        color: Srgba::hex("#0000f0").unwrap().into(),
        ..default()
    };
    
    if *game_mode != GameMode::Human {
        let q_agent = match crate::ai::agent::QAgent::load(0.15, 0.995, 0.3) {
            Ok(agent) => agent,
            Err(e) => {
                eprintln!("Failed to load AI model: {}", e);
                QAgent::new(0.15, 0.995, 0.3).unwrap_or_else(|e| {
                    panic!("Failed to load or create Q agent: {}", e)
                })
            }
        };
        return (sprite, Some(q_agent));
    }

    return (sprite, None)
}

fn spawn_player(
    In(input): In<(Sprite, Option<QAgent>)>,
    mut commands: Commands,
) {
    commands.spawn((
        Player,
        input.0,
        Transform::from_xyz(-CANVAS_SIZE.x/4., 0., 1.),
    ));
}

fn spawn_player_with_ai(
    In(input): In<(Sprite, Option<QAgent>)>,
    mut commands: Commands,
    game_mode: Res<GameMode>
) {
    commands.spawn((
        Player,
        input.0,
        Transform::from_xyz(-CANVAS_SIZE.x/4., 0., 1.),
        AIAgent::new(input.1.expect("q agent not created"), *game_mode == GameMode::Training),
    ));
}

fn gravity(
    mut transforms: Query<(
        &mut Transform,
        &mut Velocity,
        &Gravity,
    )>,
    time: Res<Time>,
) {
    for (mut transform , mut velocity, gravity) in &mut transforms {
        velocity.0 -= gravity.0 * time.delta_secs();

        transform.translation.y += velocity.0 * time.delta_secs();
    }
}

fn controls(
    mut commands: Commands,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    key_codes: Res<ButtonInput<KeyCode>>,
    game_mode: Res<GameMode>,
) {
    if *game_mode != GameMode::Human {
        return;
    }

    if mouse_buttons.any_just_pressed([
        MouseButton::Left,
        MouseButton::Right,
    ]) || key_codes.just_pressed(KeyCode::Space) {
        commands.trigger(Jump);
    }
}

fn ai_controls(
    mut commands: Commands,
    mut query: Query<(&Transform, &Velocity, &mut AIAgent), With<Player>>,
    pipes: Query<&Transform, With<Pipe>>,
    game_mode: Res<GameMode>,
) {
    if *game_mode == GameMode::Human {
        return;
    }

    for (player_transform, player_velocity, mut ai_agent) in query.iter_mut() {
        let closest_pipe = pipes
            .iter()
            .min_by_key(|pipe_transform| {
                let distance = (pipe_transform.translation.x - player_transform.translation.x).abs() as i32;
                distance
            });

        if let Some(pipe_transform) = closest_pipe {
            let pipe_x = pipe_transform.translation.x;
            let bird_x = player_transform.translation.x;
            let bird_y = player_transform.translation.y;
            let bird_speed = player_velocity.0;
            let pipe_top_y = pipe_transform.translation.y;

            let state = AIGameState::normalize(
                bird_y,
                bird_speed,
                pipe_top_y,
                pipe_x,
                bird_x,
                CANVAS_SIZE.y,
                CANVAS_SIZE.x,
            );
            let action = if *game_mode == GameMode::Training {
                // En mode training: exploration avec epsilon-greedy
                if rand::random_bool(ai_agent.agent.exploration_rate as f64) {
                    // Utiliser le PRNG intégré du QAgent
                    ai_agent.agent.select_action_training()
                } else {
                    if let Ok(action) = ai_agent.agent.best_action(state) {
                        action
                    } else {
                        Action::DoNothing
                    }
                }
            } else {
                if let Ok(action) = ai_agent.agent.best_action(state) {
                    action
                } else {
                    Action::DoNothing
                }
            };

            ai_agent.last_state = Some(state);
            ai_agent.last_action = Some(action);

            use crate::ai::agent::Action;
            if action == Action::Jump {
                commands.trigger(Jump);
            }
        }
    }
}

fn jump(
    _: On<Jump>,
    mut velocity: Single<&mut Velocity, With<Player>>
) {
    velocity.0 = JUMP_FORCE;
}

fn check_in_bounds(
    player: Single<&Transform, With<Player>>,
    mut commands: Commands,
) {
    if player.translation.y < -CANVAS_SIZE.y/2. - PLAYER_SIZE
    || player.translation.y > CANVAS_SIZE.y/2. + PLAYER_SIZE {
        commands.trigger(EndGame);
    }
}

fn respawn_on_endgame(
    _: On<EndGame>,
    mut commands: Commands,
    player: Single<Entity, With<Player>>,
) {
    commands.entity(*player).insert((
        Transform::from_xyz(-CANVAS_SIZE.x/4., 0., 1.),
        Velocity(0.),
    ));
}

fn enforce_bird_direction(
    mut player: Single<(&mut Transform, &Velocity), With<Player>>
) {
    let calculated_velocity = Vec2::new(PIPE_SPEED, player.1.0);
    player.0.rotation = Quat::from_rotation_z(calculated_velocity.to_angle());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_app() -> App {
        let mut app = App::new();

        app.add_plugins(MinimalPlugins);

        app
    }

    #[test]
    fn test_player_gravity() {
        let (mut expected_velocity, gravity) = (100., 500.);

        let mut app = create_test_app();
        app.add_systems(FixedUpdate, player::gravity);

        app.world_mut().spawn((
            Player,
            Gravity(gravity),
            Velocity(expected_velocity),
            Transform::default()
        ));
        
        app.update();
        let delta_time = app.world().resource::<Time<Fixed>>().timestep();
        std::thread::sleep(delta_time);
        app.update();

        expected_velocity -= gravity * delta_time.as_secs_f32();

        let velocity = app.world_mut().query_filtered::<&Velocity, With<Player>>().single_mut(app.world_mut()).expect("Player not found");
        assert!((velocity.0 - expected_velocity).abs() < 0.001, "velocity ({}) should be equal to {}", velocity.0, expected_velocity)
    }

    #[test]
    fn test_player_jump() {
        let mut app: App = create_test_app();
        app.add_observer(jump);
        app.world_mut().spawn((
            Player,
            Transform::default()
        ));
        app.update();

        app.world_mut().trigger(Jump);

        app.update();

        let velocity = app.world_mut().query_filtered::<&Velocity, With<Player>>().single_mut(app.world_mut()).expect("Player not found");

        assert!((velocity.0 - JUMP_FORCE).abs() < 0.001, "velocity ({}) should be equal to jump force({})", velocity.0, JUMP_FORCE)
    }

    #[test]
    fn test_player_in_bounds_at_start() {
        let mut app: App = create_test_app();
        spawn_player(In((Sprite::default(), None)), app.world_mut().commands());

        app.update();

        let pos = app.world_mut().query_filtered::<&Transform, With<Player>>().single_mut(app.world_mut()).expect("Player not found").translation;
       
        assert!(pos.y > -CANVAS_SIZE.y/2. - PLAYER_SIZE, "player under the canvas' bounds");
        assert!(pos.y < CANVAS_SIZE.y/2. + PLAYER_SIZE, "player over the canvas' bounds");
        assert!(pos.x > -CANVAS_SIZE.x/2. - PLAYER_SIZE, "player to the left of the canvas' bounds");
        assert!(pos.x < CANVAS_SIZE.x/2. + PLAYER_SIZE, "player to the right of the canvas' bounds");
    }

    #[test]
    fn test_player_in_bounds_check() {
        #[derive(Resource, Default)]
        struct PlayerWentOutOfBounds(bool);
        
        let mut app: App = create_test_app();
        app.insert_resource(PlayerWentOutOfBounds(false));
        app.add_systems(Update, check_in_bounds);
        app.add_observer(|_: On<EndGame>, mut triggered: ResMut<PlayerWentOutOfBounds>| {triggered.0 = true;});
        app.world_mut().spawn((
            Player,
            Transform::from_xyz(0., 0., 0.)
        ));
        
        app.update();
        assert!(!app.world().resource::<PlayerWentOutOfBounds>().0, "player shouldn't have gone outside of canvas' bounds yet");

        app.world_mut().query_filtered::<&mut Transform, With<Player>>().single_mut(app.world_mut()).expect("Player not found").translation.y = CANVAS_SIZE.y + PLAYER_SIZE;
        app.update();

        assert!(app.world().resource::<PlayerWentOutOfBounds>().0, "player should have gone outside of canvas' bounds by now");
    }
}