use bevy::{
    prelude::*,
    image::{
        ImageLoaderSettings,
        ImageAddressMode
    },
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{
        Material2d, Material2dPlugin
    },
    camera::ScalingMode,
    color::palettes::tailwind::RED_400,
    math::bounding::{
        Aabb2d, BoundingCircle, IntersectsVolume
    }
};
use flappy_bird::*;
use flappy_bird::pipe::*;
use flappy_bird::player::*;
use flappy_bird::score::*;
use flappy_bird::menu::*;
use flappy_bird::ai::training::*;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct MovingBackgroundMaterial {
    #[texture(0)]
    #[sampler(1)]
    pub color_texture: Handle<Image>,
    #[uniform(2)]
    pub enabled: u32,
    #[uniform(3)]
    pub time: f32
}

impl Material2d for MovingBackgroundMaterial {
    fn fragment_shader() -> ShaderRef {
        "background.wgsl".into()
    }
}

fn main() -> AppExit {
    App::new()
    .add_plugins(DefaultPlugins)
    .add_plugins((MenuPlugin, PlayerPlugin, PipePlugin, ScorePlugin, TrainingPlugin, Material2dPlugin::<MovingBackgroundMaterial>::default()))
    .add_systems(Startup, startup)
    .add_systems(OnEnter(GameState::Playing), enable_background_movement)
    .add_systems(OnEnter(GameState::Training), enable_background_movement)
    .add_systems(OnExit(GameState::Playing), cleanup_game)
    .add_systems(OnExit(GameState::Training), cleanup_game)
    .add_systems(Update, (update_material_time).run_if(in_state(GameState::Playing).or(in_state(GameState::Training))))
    .add_systems(FixedUpdate, (check_collisions).run_if(in_state(GameState::Playing).or(in_state(GameState::Training))))
    .run()
}

fn startup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<MovingBackgroundMaterial>>,
    mut gizmo_config: ResMut<GizmoConfigStore>
) {
    let (config, _) = gizmo_config
        .config_mut::<DefaultGizmoConfigGroup>();
    config.enabled = false;

    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMax {
                max_width: CANVAS_SIZE.x,
                max_height: CANVAS_SIZE.y,
            },
            ..OrthographicProjection::default_2d()
        })
    ));

    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(
            CANVAS_SIZE.x,
            CANVAS_SIZE.x
        ))),
        MeshMaterial2d(materials.add(MovingBackgroundMaterial {
            color_texture: asset_server.load_with_settings(
                "background_color_grass.png",
                |settings: &mut ImageLoaderSettings| {
                    settings
                        .sampler
                        .get_or_init_descriptor()
                        .set_address_mode(
                            ImageAddressMode::Repeat
                        );
                }
            ),
            enabled: 0,
            time: 0.
        })),
        Transform::default()
    ));
}

fn enable_background_movement(
    mut materials: ResMut<Assets<MovingBackgroundMaterial>>,
    background: Single<&MeshMaterial2d<MovingBackgroundMaterial>>
) {
    if let Some(material) = materials.get_mut(&background.0) {
        material.enabled = 1;
    }
}

fn update_material_time(
    mut materials: ResMut<Assets<MovingBackgroundMaterial>>,
    background: Single<&MeshMaterial2d<MovingBackgroundMaterial>>, 
    time: Res<Time>
) {
    if let Some(material) = materials.get_mut(&background.0) {
        material.time += time.delta_secs();
    }

}

fn cleanup_game(
    mut commands: Commands,
    pipes: Query<Entity, With<Pipe>>,
    players: Query<Entity, With<Player>>,
) {
    for pipe in pipes.iter() {
        commands.entity(pipe).despawn();
    }
    for player in players.iter() {
        commands.entity(player).despawn();
    }
}

fn check_collisions(
    mut commands: Commands,
    player: Single<(&Sprite, Entity), With<Player>>,
    pipe_segments: Query<(&Sprite, Entity), Or<(With<PipeTop>, With<PipeBottom>)>>,
    pipe_gaps: Query<(&Sprite, Entity), With<PointsGate>>,
    mut gizmos: Gizmos,
    transform_helper: TransformHelper
) -> Result<()> {
    let player_transform = transform_helper.compute_global_transform(player.1)?;
    let player_collider = BoundingCircle::new(player_transform.translation().xy(), PLAYER_SIZE/2.);

    gizmos.circle_2d(player_transform.translation().xy(), PLAYER_SIZE/2., RED_400);

    for (sprite, entity) in &pipe_segments {
        let pipe_transform = transform_helper.compute_global_transform(entity)?;
        let pipe_collider = Aabb2d::new(pipe_transform.translation().xy(), sprite.custom_size.unwrap()/2.);

        gizmos.rect_2d(pipe_transform.translation().xy(), sprite.custom_size.unwrap(), RED_400);

        if player_collider.intersects(&pipe_collider) {
            commands.trigger(EndGame);
        }
    }

    for (sprite, entity) in &pipe_gaps {
        let gap_transform = transform_helper.compute_global_transform(entity)?;
        let gap_collider = Aabb2d::new(gap_transform.translation().xy(), sprite.custom_size.unwrap()/2.);

        gizmos.rect_2d(gap_transform.translation().xy(), sprite.custom_size.unwrap(), RED_400);

        if player_collider.intersects(&gap_collider) {
            commands.trigger(ScorePoint);
            commands.entity(entity).despawn();
        }
    }

    Ok(())
}


#[cfg(test)]
mod test {
    use super::*;

    fn create_test_app() -> App {
        let mut app = App::new();

        app.add_plugins(MinimalPlugins);

        app
    }

    #[test]
    fn test_collision_detection() {
        #[derive(Resource, Default)]
        struct PlayerPipeCollisionTriggered(bool);

        let mut app = create_test_app();
        app.insert_resource(PlayerPipeCollisionTriggered(false));
        app.insert_resource(GameMode::Human);
        app.add_plugins((PlayerPlugin, PipePlugin, ScorePlugin));
        app.add_plugins((AssetPlugin::default(), ImagePlugin::default(), bevy::gizmos::GizmoPlugin::default(), bevy::input::InputPlugin::default()));
        app.add_systems(Update, check_collisions);
        app.add_observer(|_: On<EndGame>, mut triggered: ResMut<PlayerPipeCollisionTriggered>| {triggered.0 = true;});
        app.add_observer(|_: On<ScorePoint>| {println!("score point !");});

        // Créer le Player manuellement puisque OnEnter ne se déclenche pas dans les tests
        app.world_mut().spawn((
            Player,
            Transform::from_xyz(-CANVAS_SIZE.x/4., 0., 1.),
            Sprite {
                custom_size: Some(Vec2::splat(PLAYER_SIZE)),
                ..default()
            },
        ));

        let pipe_offset = PLAYER_SIZE;
        app.world_mut().spawn((
            Transform::from_xyz(0., 0., 0.),
            Pipe,
            children![
                (
                    Transform::from_xyz(0., CANVAS_SIZE.x/2. + pipe_offset, 0.),
                    Sprite {custom_size: Some(Vec2::splat(CANVAS_SIZE.x/2.)), ..default()},
                    PipeTop
                ),
                (
                    Transform::from_xyz(0., 0., 0.),
                    Sprite {custom_size: Some(Vec2{x: PLAYER_SIZE, y: pipe_offset*2.}), ..default()},
                    PointsGate
                ),
                (
                    Transform::from_xyz(0., -CANVAS_SIZE.x/2. - pipe_offset, 0.),
                    Sprite {custom_size: Some(Vec2::splat(CANVAS_SIZE.x/2.)), ..default()},
                    PipeBottom
                )

            ]
        ));

        app.update();

        let mut player = app.world_mut().query_filtered::<&mut Transform, With<Player>>().single_mut(app.world_mut()).expect("Player not found");
        player.translation.x = 0.;
        player.translation.y = 0.;
        app.update();

        let score = app.world().get_resource::<Score>().expect("score resource not found");
        assert_eq!(score.0, 1, "a score point should have been scored");


        let mut player = app.world_mut().query_filtered::<&mut Transform, With<Player>>().single_mut(app.world_mut()).expect("Player not found");
        player.translation.y = CANVAS_SIZE.x/2. + pipe_offset;

        app.update();

        let collision_triggered = app.world().get_resource::<PlayerPipeCollisionTriggered>().expect("score resource not found");
        assert!(collision_triggered.0, "a collision should have occured");
        let score = app.world().get_resource::<Score>().expect("score resource not found");
        assert_eq!(score.0, 0, "the score should have been reset to 0");
    }
}