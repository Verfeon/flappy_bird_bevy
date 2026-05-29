use bevy::prelude::*;
use crate::*;
use crate::menu::GameState;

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
struct Velocity(f32);

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Playing), load_player_sprite);
        app.add_systems(Update, (controls, enforce_bird_direction).run_if(in_state(GameState::Playing)));
        app.add_systems(FixedUpdate, (gravity, check_in_bounds).run_if(in_state(GameState::Playing)));
        app.add_observer(respawn_on_endgame);
        app.add_observer(jump);
    }
}

fn load_player_sprite(
    commands: Commands,
    asset_server: Res<AssetServer>
) {
    let sprite = Sprite {
        custom_size: Some(Vec2::splat(PLAYER_SIZE)),
        image: asset_server.load("bevy-bird.png"),
        color: Srgba::hex("#0000f0").unwrap().into(),
        ..default()
    };
    spawn_player(commands, sprite);
}

fn spawn_player(
    mut commands: Commands,
    sprite: Sprite
) {
    commands.spawn((
        Player,
        sprite,
        Transform::from_xyz(-CANVAS_SIZE.x/4., 0., 1.),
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
) {
    if mouse_buttons.any_just_pressed([
        MouseButton::Left,
        MouseButton::Right,
    ]) || key_codes.just_pressed(KeyCode::Space) {
        commands.trigger(Jump);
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
    player: Single<Entity, With<Player>>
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
        spawn_player(app.world_mut().commands(), Sprite::default());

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