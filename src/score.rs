use bevy::prelude::*;
use crate::*;

#[derive(Resource, Default)]
pub struct Score(pub u32);

#[derive(Event)]
pub struct ScorePoint;

#[derive(Component)]
struct ScoreText;

pub struct ScorePlugin;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Score>();
        app.add_systems(OnEnter(GameState::Playing), spawn_score_text);
        app.add_systems(OnEnter(GameState::Training), spawn_score_text);
        app.add_systems(Update, score_update.run_if(resource_changed::<Score>).run_if(in_state(GameState::Playing).or(in_state(GameState::Training))));
        app.add_observer(reset_on_endgame);
        app.add_observer(increment_on_score_point);
    }
}

fn spawn_score_text(
    mut commands: Commands
) {
    commands.spawn((
        Node {
            width: percent(100.),
            margin: px(20.).top(),
            ..default()
        },
        Text::new("0"),
        TextLayout::new_with_justify(Justify::Center),
        TextFont {
            font_size: 33.,
            ..default()
        },
        TextColor(Srgba::hex("#202020").unwrap().into()),
        ScoreText
    ));
}

fn score_update(
    mut query: Query<&mut Text, With<ScoreText>>,
    score: Res<Score>
) {
    for mut span in &mut query {
        span.0 = score.0.to_string();
    }
}

fn reset_on_endgame(
    _: On<EndGame>,
    mut score: ResMut<Score>
) {
    score.0 = 0;
}

fn increment_on_score_point(
    _: On<ScorePoint>,
    mut score: ResMut<Score>
) {
    score.0 += 1;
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
    fn test_initialisation_score() {
        let mut app = create_test_app();
        app.init_resource::<Score>();
        app.update();

        let score = app.world().get_resource::<Score>().expect("Score resource must exist");
        assert_eq!(score.0, 0, "Score must be 0 at initialisation.");
    }

    #[test]
    fn test_increment_score() {
        let mut app = create_test_app();
        app.init_resource::<Score>();
        app.add_observer(increment_on_score_point);

        let score = app.world().get_resource::<Score>().expect("Score resource must exist");
        assert_eq!(score.0, 0, "Score must be 0 at initialisation.");

        app.world_mut().trigger(ScorePoint);

        let score = app.world().get_resource::<Score>().expect("Score resource must exist");
        assert_eq!(score.0, 1);
    }

    #[test]
    fn test_score_reset() {
        let mut app = create_test_app();
        app.init_resource::<Score>();
        app.add_observer(reset_on_endgame);
        let mut score = app.world_mut().get_resource_mut::<Score>().expect("Score resource must exist");

        score.0 = 42;

        let score = app.world().get_resource::<Score>().expect("Score resource must exist");
        assert_eq!(score.0, 42);

        app.world_mut().trigger(EndGame);

        let score = app.world().get_resource::<Score>().expect("Score resource must exist");
        assert_eq!(score.0, 0);
    }
}