use bevy::{
    prelude::*
};
use crate::*;
use crate::GameState;

const PIPE_SIZE: Vec2 = Vec2::new(32., CANVAS_SIZE.y);

const GAP_SIZE: f32 = 100.;
const BASE_SPAWN_INTERVAL_IN_SECONDS: f32 = 1.5;

#[derive(Resource, Default)]
struct PipeSpeedMultiplier(pub f32);

#[derive(Resource, Default)]
struct PipeSpawnTimer(pub f32);

#[derive(Component, Default)]
pub struct PipeOscillation {
    enabled: bool,
    center: f32,
    amplitude: f32,
    offset: f32
}

#[derive(Component)]
#[require(PipeOscillation)]
pub struct Pipe;

#[derive(Component)]
pub struct PipeTop;

#[derive(Component)]
pub struct PipeBottom;

#[derive(Component)]
pub struct PointsGate;


pub struct PipePlugin;

impl Plugin for PipePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PipeSpeedMultiplier(1.0));
        app.insert_resource(PipeSpawnTimer(BASE_SPAWN_INTERVAL_IN_SECONDS));
        app.add_systems(FixedUpdate, (despawn_pipes, shift_pipes_to_the_left, spawn_pipes, move_pipes_vertically).run_if(in_state(GameState::Playing).or(in_state(GameState::Training))));
        app.add_observer(reset_resources_on_end_game);
        app.add_observer(despawn_all_pipes_on_end_game);
    }
}

fn spawn_pipes(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    time: Res<Time>,
    speed_multiplier: Res<PipeSpeedMultiplier>,
    mut spawn_timer: ResMut<PipeSpawnTimer>
) {
    spawn_timer.0 += time.delta_secs();
    
    let spawn_interval = BASE_SPAWN_INTERVAL_IN_SECONDS / speed_multiplier.0;
    
    if spawn_timer.0 < spawn_interval {
        return;
    }
    
    spawn_timer.0 = 0.0;
    
    let image = asset_server.load_with_settings(
        "pipe.png",
        |settings: &mut bevy::image::ImageLoaderSettings| {
            settings.sampler
                .get_or_init_descriptor()
                .set_filter(bevy::image::ImageFilterMode::Nearest);
        }
    );
    let image_mode = SpriteImageMode::Sliced(
        TextureSlicer {
            border: BorderRect::axes(8., 19.),
            center_scale_mode: SliceScaleMode::Stretch,
            ..default()
        },
    );

    let transform = Transform::from_xyz(CANVAS_SIZE.x/2., 0., 1.);
    let gap_y_position = (time.elapsed_secs() * 2.32513).sin() * CANVAS_SIZE.y/4.;
    let pipe_offset = PIPE_SIZE.y/2. + GAP_SIZE/2.;
    let amplitude = (time.elapsed_secs()).sin() * (CANVAS_SIZE.y/4. - gap_y_position.abs());
    let enabled = rand::random_bool((time.elapsed_secs_f64()/100.).min(1.));

    commands.spawn((
        transform,
        Visibility::Visible,
        Pipe,
        PipeOscillation {
            enabled: enabled,
            center: transform.translation.y,
            amplitude: amplitude,
            offset: time.elapsed_secs()
        },
        children![
            (
                Sprite {
                    image: image.clone(),
                    custom_size: Some(PIPE_SIZE),
                    image_mode: image_mode.clone(),
                    ..default()
                },
                Transform::from_xyz(0., gap_y_position + pipe_offset, 1.),
                PipeTop
            ),
            (
                Visibility::Hidden,
                Sprite {
                    color: Color::WHITE,
                    custom_size: Some(Vec2::new(10., GAP_SIZE)),
                    ..default()
                },
                Transform::from_xyz(0., gap_y_position, 1.),
                PointsGate
            ),
            (
                Sprite {
                    image: image,
                    custom_size: Some(PIPE_SIZE),
                    image_mode: image_mode,
                    ..default()
                },
                Transform::from_xyz(0., gap_y_position - pipe_offset, 1.),
                PipeBottom
            )

        ]
    ));
}

fn shift_pipes_to_the_left(
    mut pipes: Query<&mut Transform, With<Pipe>>,
    time: Res<Time>,
    mut speed_multiplier: ResMut<PipeSpeedMultiplier>
) {
    let delta_secs = time.delta_secs();
    speed_multiplier.0 += delta_secs * 0.02;
    
    for mut pipe in &mut pipes {
        pipe.translation.x -= PIPE_SPEED * speed_multiplier.0 * delta_secs;
    }
}

fn despawn_pipes(
    mut commands: Commands,
    pipes: Query<(Entity, &Transform), With<Pipe>>,
) {
    for (entity, transform) in pipes.iter() {
        if transform.translation.x < -(CANVAS_SIZE.x/2. + PIPE_SIZE.x) {
            commands.entity(entity).despawn();
        }
    }
}

fn despawn_all_pipes_on_end_game(
    _: On<EndGame>,
    mut commands: Commands,
    pipes: Query<Entity, With<Pipe>>
) {
    for entity in pipes.iter() {
        commands.entity(entity).despawn();
    }
}

fn reset_resources_on_end_game(
    _: On<EndGame>,
    mut speed_multiplier: ResMut<PipeSpeedMultiplier>,
    mut spawn_timer: ResMut<PipeSpawnTimer>
) {
    speed_multiplier.0 = 1.0;
    spawn_timer.0 = BASE_SPAWN_INTERVAL_IN_SECONDS;
}

fn move_pipes_vertically(
    mut pipes: Query<(&mut Transform, &PipeOscillation), With<Pipe>>,
    time: Res<Time>,
) {
    let elapsed_secs = time.elapsed_secs();
    for (mut transform, oscillation) in &mut pipes {
        if oscillation.enabled {
            transform.translation.y =  (oscillation.center + elapsed_secs + oscillation.offset).sin() * oscillation.amplitude;
        }
    }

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
    fn test_pipes_go_to_the_left() {
        let mut app = create_test_app();
        app.init_resource::<PipeSpeedMultiplier>();
        app.add_systems(FixedUpdate, shift_pipes_to_the_left);

        let initial_x_position = 100.;
        app.world_mut().spawn((
            Pipe,
            Transform::from_xyz(initial_x_position, 0., 0.)
        ));

        app.update();
        let delta_time = app.world().resource::<Time<Fixed>>().timestep();
        std::thread::sleep(delta_time);
        app.update();

        let pipe = app.world_mut().query_filtered::<&Transform, With<Pipe>>().single_mut(app.world_mut()).expect("Pipe not found");
        assert!(pipe.translation.x < initial_x_position);
    }

    #[test]
    fn test_despawn_pipes() {
        let mut app = create_test_app();
        app.add_systems(FixedUpdate, despawn_pipes);
        app.world_mut().spawn((
            Pipe,
            Transform::from_xyz(0., 0., 0.)
        ));
        app.update();

        let mut pipe = app.world_mut().query_filtered::<&mut Transform, With<Pipe>>().single_mut(app.world_mut()).expect("Pipe not found");
        pipe.translation.x = -CANVAS_SIZE.x - PIPE_SIZE.x;
        let delta_time = app.world().resource::<Time<Fixed>>().timestep();
        std::thread::sleep(delta_time);
        app.update();

        let nb_pipes = app.world_mut().query_filtered::<&Transform, With<Pipe>>().iter(app.world()).count();
        assert_eq!(nb_pipes, 0, "The pipe should have been despawned");
    }
}