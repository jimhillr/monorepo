//! The practice screen in Bevy: one 2D mesh per layer (`shapes.rs`),
//! rebuilt only when the practice changes, so a still screen costs
//! nothing. The pointer (mouse, pen or finger) draws; the button under
//! the stage, Enter or Space skips, says Done or starts again.
#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy systems take Res, Query and EventWriter by value"
)]

use crate::embed::{self, Call};
use crate::practice::{Phase, Practice};
use crate::shapes::{Layer, layer};
use crate::stage::Stage;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::sprite::{MaterialMesh2dBundle, Mesh2dHandle};
use bevy::window::{PrimaryWindow, RequestRedraw};
use bevy::winit::{UpdateMode, WinitSettings};
use std::time::Duration;

/// Blue Eel's colors, as the web app's canvas uses them
/// (`blue_eel/src/canvas_js.rs`).
pub mod colors {
    use bevy::color::Color;

    pub const PAPER: Color = Color::srgb(0.976, 0.969, 0.941); // #F9F7F0
    pub const LINES: Color = Color::srgb(0.027, 0.165, 0.251); // #072A40
    pub const EEL: Color = Color::srgb(0.094, 0.718, 0.745); // #18B7BE
    pub const INK: Color = Color::srgb(0.090, 0.549, 0.643); // #178CA4
    pub const OFF_LETTER: Color = Color::srgb(0.851, 0.400, 0.122); // #D9661F
    pub const START: Color = Color::srgb(0.353, 0.506, 0.0); // #5A8100
    pub const END: Color = Color::srgb(0.718, 0.282, 0.012); // #B74803
    pub const BUTTON: Color = Color::srgb(0.055, 0.478, 0.502); // #0E7A80
    // Opaque tints of EEL and START on the paper, so overlapping lit
    // stretches don't darken where they meet.
    pub const LIT: Color = Color::srgb(0.792, 0.925, 0.925); // #CAECEC
    pub const LIT_PASSED: Color = Color::srgb(0.851, 0.902, 0.769); // #D9E6C4
    pub const WHITE: Color = Color::WHITE;
}

/// The practice and where it is drawn.
#[derive(Resource)]
pub struct Screen {
    pub practice: Practice,
    pub stage: Stage,
    /// Seconds left of the reward after a pass.
    pub reward: f32,
    /// Whether the screen is inside Blue Eel's web page (`embed.rs`),
    /// whose own buttons, Enter key and feedback stand in for the
    /// screen's button and reward.
    pub embedded: bool,
}

/// The reward's length, in seconds.
const REWARD: f32 = 0.9;
/// Sparks in the reward.
const SPARKS: usize = 14;

/// One of the reward's sparks: which one, out of [`SPARKS`].
#[derive(Component)]
struct Spark(usize);

/// Adds the practice screen for `practice` to an app.
pub struct PracticeScreen {
    pub practice: Practice,
    /// Inside Blue Eel's web page, driven by its calls (`embed.rs`).
    pub embedded: bool,
}

impl Plugin for PracticeScreen {
    fn build(&self, app: &mut App) {
        let stage = Stage::fit(
            crate::lesson::width(&self.practice.demonstration),
            Vec2::new(800.0, 600.0),
            bar(self.embedded),
        );
        app.insert_resource(ClearColor(colors::PAPER))
            .insert_resource(Screen {
                practice: self.practice.clone(),
                stage,
                reward: 0.0,
                embedded: self.embedded,
            })
            .add_systems(Startup, spawn)
            .add_systems(
                Update,
                (fit, play, pointer, keys, calls, redraw, reward, pace).chain(),
            );
    }
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2dBundle::default());
    for l in Layer::ALL {
        commands.spawn((
            MaterialMesh2dBundle {
                mesh: Mesh2dHandle(meshes.add(empty())),
                material: materials.add(ColorMaterial::from(color(l, None))),
                transform: Transform::from_xyz(0.0, 0.0, l.z()),
                ..default()
            },
            l,
        ));
    }
    let spark = meshes.add(empty());
    for i in 0..SPARKS {
        commands.spawn((
            MaterialMesh2dBundle {
                mesh: Mesh2dHandle(spark.clone()),
                material: materials.add(ColorMaterial::from(colors::START)),
                transform: Transform::from_xyz(0.0, 0.0, 20.0),
                visibility: Visibility::Hidden,
                ..default()
            },
            Spark(i),
        ));
    }
}

/// A mesh with nothing visible in it.
fn empty() -> Mesh {
    to_mesh(&crate::ink::Triangles {
        positions: vec![Vec2::ZERO; 3],
        indices: vec![0, 0, 0],
    })
}

fn to_mesh(t: &crate::ink::Triangles) -> Mesh {
    if t.indices.is_empty() {
        return empty();
    }
    let positions: Vec<[f32; 3]> = t.positions.iter().map(|p| [p.x, p.y, 0.0]).collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(Indices::U32(t.indices.clone()))
}

/// A layer's color for the practice as it is (`None` before it starts).
#[must_use]
pub fn color(l: Layer, practice: Option<&Practice>) -> Color {
    let phase = practice.map(|p| p.phase);
    match l {
        Layer::Guides => colors::LINES,
        Layer::Lit if phase == Some(Phase::Passed) => colors::LIT_PASSED,
        Layer::Lit => colors::LIT,
        Layer::Demonstration | Layer::Pen => colors::EEL,
        Layer::Ink => match practice {
            Some(p) if p.phase == Phase::Missed || (p.live && !p.on_the_letter()) => {
                colors::OFF_LETTER
            }
            _ => colors::INK,
        },
        Layer::StartDots => colors::START,
        Layer::EndDots => colors::END,
        Layer::Button => colors::BUTTON,
        Layer::ButtonIcon => colors::WHITE,
    }
}

/// Refits the stage when the window changes size.
fn fit(mut screen: ResMut<Screen>, windows: Query<&Window, With<PrimaryWindow>>) {
    let Ok(window) = windows.get_single() else {
        return;
    };
    let size = Vec2::new(window.width(), window.height());
    if size != screen.stage.window && size.min_element() > 0.0 {
        let width = crate::lesson::width(&screen.practice.demonstration);
        screen.stage = Stage::fit(width, size, bar(screen.embedded));
        screen.practice.changed = true;
    }
}

/// Plays the demonstration, asking for frames only while it draws.
fn play(time: Res<Time>, mut screen: ResMut<Screen>, mut redraw: EventWriter<RequestRedraw>) {
    if screen.practice.phase == Phase::Watching {
        // A long frame (a hidden tab) doesn't skip the demonstration.
        screen.practice.tick(time.delta_seconds().min(0.1));
        redraw.send(RequestRedraw);
    }
}

/// The pointer, from a mouse or the first finger: logical pixels from the
/// window's top left, and whether it went down, moved while down or lifted.
fn pointer(
    mut screen: ResMut<Screen>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    let cursor = windows.get_single().ok().and_then(Window::cursor_position);
    let first = touches.iter().next();
    let (at, down, held, up) = if let Some(t) = first {
        (
            Some(t.position()),
            touches.just_pressed(t.id()),
            true,
            false,
        )
    } else if let Some(t) = touches.iter_just_released().next() {
        (Some(t.position()), false, false, true)
    } else {
        (
            cursor,
            mouse.just_pressed(MouseButton::Left),
            mouse.pressed(MouseButton::Left),
            mouse.just_released(MouseButton::Left),
        )
    };
    let Some(at) = at else {
        if up {
            screen.practice.lift();
        }
        return;
    };
    let stage = screen.stage;
    let world = stage.window_to_world(at);
    if down && stage.on_button(world) {
        screen.practice.press_button();
        if screen.practice.phase == Phase::Passed {
            screen.reward = REWARD;
        }
        return;
    }
    let units = stage.to_units(world);
    if down {
        screen.practice.press(units);
    } else if held {
        screen.practice.drag(units);
    }
    if up {
        screen.practice.lift();
    }
}

/// Enter or Space does what the button does.
fn keys(mut screen: ResMut<Screen>, keys: Res<ButtonInput<KeyCode>>) {
    if screen.embedded {
        return;
    }
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
        screen.practice.press_button();
        if screen.practice.phase == Phase::Passed {
            screen.reward = REWARD;
        }
    }
}

/// The bar under the stage: none inside the web page.
fn bar(embedded: bool) -> f32 {
    if embedded { 0.0 } else { crate::stage::BAR }
}

/// Inside the web page: applies its calls (`embed.rs`) after the
/// pointer's, and leaves what it reads back and the events it waits for.
fn calls(
    mut screen: ResMut<Screen>,
    windows: Query<(), With<PrimaryWindow>>,
    mut told: Local<(bool, u32)>,
) {
    if !screen.embedded {
        return;
    }
    let (ready, demonstrated) = &mut *told;
    if !*ready && !windows.is_empty() {
        *ready = true;
        embed::tell(embed::READY);
    }
    for call in embed::take() {
        let flush = call == Call::Flush;
        call.apply(&mut screen.practice);
        if flush {
            embed::keep_recording(&screen.practice);
            embed::tell(embed::RECORDED);
        }
    }
    if screen.practice.demonstrated != *demonstrated {
        *demonstrated = screen.practice.demonstrated;
        embed::tell(embed::DEMONSTRATED);
    }
    if screen.practice.changed {
        embed::keep_path(&screen.practice, &screen.stage);
    }
}

/// Rebuilds every layer's mesh and color, only when the practice changed.
fn redraw(
    mut screen: ResMut<Screen>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    layers: Query<(&Layer, &Mesh2dHandle, &Handle<ColorMaterial>)>,
) {
    if !screen.practice.changed {
        return;
    }
    for (l, mesh, material) in &layers {
        meshes.insert(
            &mesh.0,
            to_mesh(&layer(*l, &screen.practice, &screen.stage)),
        );
        if let Some(m) = materials.get_mut(material) {
            m.color = color(*l, Some(&screen.practice));
        }
    }
    screen.practice.changed = false;
}

/// After a pass, sparks fly out from the word and fade.
fn reward(
    time: Res<Time>,
    mut screen: ResMut<Screen>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<ColorMaterial>>),
    mut sparks: Query<(
        &Spark,
        &Mesh2dHandle,
        &Handle<ColorMaterial>,
        &mut Transform,
        &mut Visibility,
    )>,
    mut redraw: EventWriter<RequestRedraw>,
) {
    if screen.reward <= 0.0 {
        return;
    }
    screen.reward = (screen.reward - time.delta_seconds().min(0.1)).max(0.0);
    let done = 1.0 - screen.reward / REWARD;
    let stage = screen.stage;
    let middle = stage.to_world(stage.centre);
    for (spark, mesh, material, mut transform, mut visibility) in &mut sparks {
        if spark.0 == 0 {
            meshes.insert(&mesh.0, to_mesh(&crate::ink::dot(Vec2::ZERO, 6.0)));
        }
        let angle =
            std::f32::consts::TAU * crate::num::f32_of(spark.0) / crate::num::f32_of(SPARKS);
        let reach = stage.window.min_element() * 0.42 * (1.0 - (1.0 - done).powi(3));
        transform.translation = (middle + Vec2::from_angle(angle) * reach).extend(20.0);
        transform.scale = Vec3::splat(1.0 - 0.6 * done);
        if let Some(m) = materials.get_mut(material) {
            let base = if spark.0 % 2 == 0 {
                colors::START
            } else {
                colors::EEL
            };
            m.color = base.with_alpha(1.0 - done);
        }
        *visibility = if screen.reward > 0.0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    redraw.send(RequestRedraw);
}

/// How often the screen updates: every frame while the demonstration or
/// the reward moves, and otherwise only on input, so a still screen costs
/// nothing. (Asking for redraws alone stalls the reward on the web.)
fn pace(screen: Res<Screen>, settings: Option<ResMut<WinitSettings>>) {
    let Some(mut settings) = settings else {
        return;
    };
    // Inside the web page the canvas rarely has the focus (the learner
    // taps the page's buttons), so the unfocused pace follows too.
    let want = mode(&screen);
    if settings.focused_mode != want {
        settings.focused_mode = want;
    }
    if screen.embedded && settings.unfocused_mode != want {
        settings.unfocused_mode = want;
    }
}

/// The update mode the screen needs now.
#[must_use]
pub fn mode(screen: &Screen) -> UpdateMode {
    if screen.practice.phase == Phase::Watching || screen.reward > 0.0 {
        UpdateMode::Continuous
    } else {
        UpdateMode::reactive_low_power(Duration::from_secs(5))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sparkhill_tracing::letters::Letters;

    #[test]
    fn the_ink_turns_orange_off_the_letter_and_after_a_miss() {
        let mut p = Practice::new(Letters::default(), "o").unwrap_or_else(|| panic!("o"));
        p.skip();
        assert_eq!(color(Layer::Ink, Some(&p)), colors::INK);
        p.press(Vec2::new(400.0, 150.0));
        assert_eq!(color(Layer::Ink, Some(&p)), colors::OFF_LETTER);
        p.done();
        assert_eq!(p.phase, Phase::Missed);
        assert_eq!(color(Layer::Ink, Some(&p)), colors::OFF_LETTER);
    }

    #[test]
    fn the_corridor_turns_green_on_a_pass() {
        let mut p = Practice::new(Letters::default(), "l").unwrap_or_else(|| panic!("l"));
        p.skip();
        let demo = p.demonstration.clone();
        for s in &demo {
            p.press(s[0]);
            s[1..].iter().for_each(|q| p.drag(*q));
            p.lift();
        }
        assert_eq!(color(Layer::Lit, Some(&p)), colors::LIT);
        p.done();
        assert_eq!(color(Layer::Lit, Some(&p)), colors::LIT_PASSED);
    }

    #[test]
    fn a_mesh_is_never_empty_so_the_renderer_always_has_a_buffer() {
        let m = to_mesh(&crate::ink::Triangles::default());
        assert_eq!(m.count_vertices(), 3);
        let dot = to_mesh(&crate::ink::dot(Vec2::ZERO, 1.0));
        assert_eq!(dot.count_vertices(), 17);
    }

    /// The whole screen in a headless app: the systems run, the
    /// demonstration plays and the meshes are built, with no window.
    #[test]
    fn the_screen_plays_the_demonstration_headless() {
        let practice = Practice::new(Letters::default(), "b").unwrap_or_else(|| panic!("b"));
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::input::InputPlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<ColorMaterial>()
        .add_event::<RequestRedraw>()
        .add_plugins(PracticeScreen {
            practice,
            embedded: false,
        });
        app.update();
        let layers = app.world_mut().query::<&Layer>().iter(app.world()).count();
        assert_eq!(layers, Layer::ALL.len());
        for _ in 0..5 {
            app.update();
        }
        let screen = app.world().resource::<Screen>();
        assert!(!screen.practice.changed, "redrawn and settled");
        let meshes = app.world().resource::<Assets<Mesh>>();
        assert!(meshes.len() >= Layer::ALL.len());
    }
}
