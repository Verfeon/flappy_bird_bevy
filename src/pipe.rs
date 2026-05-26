use bevy::{
    prelude::*, time::common_conditions::on_timer
};
use std::time::Duration;
use crate::*;

const PIPE_SIZE: Vec2 = Vec2::new(32., CANVAS_SIZE.y);

const GAP_SIZE: f32 = 100.;

#[derive(Component)]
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
        app.add_systems(FixedUpdate, (despawn_pipes, shift_pipes_to_the_left, spawn_pipes.run_if(on_timer(Duration::from_millis(1000)))));
    }
}

fn spawn_pipes(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    time: Res<Time>
) {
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

    commands.spawn((
        transform,
        Visibility::Visible,
        Pipe,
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

pub fn shift_pipes_to_the_left(
    mut pipes: Query<&mut Transform, With<Pipe>>,
    time: Res<Time>
) {
    for mut pipe in &mut pipes {
        pipe.translation.x -= PIPE_SPEED * time.delta_secs();
    }
}

fn despawn_pipes(
    mut commands: Commands,
    pipes: Query<(Entity, &Transform), With<Pipe>>
) {
    for (entity, transform) in pipes.iter() {
        if transform.translation.x < -(CANVAS_SIZE.x/2. + PIPE_SIZE.x) {
            commands.entity(entity).despawn();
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