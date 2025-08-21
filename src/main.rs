use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};
use bevy::{
    core_pipeline::Skybox,
    render::render_resource::{TextureViewDescriptor, TextureViewDimension},
};

use bevy_inspector_egui::bevy_egui::EguiPlugin;
use bevy_inspector_egui::quick::WorldInspectorPlugin;

use std::f32::consts::FRAC_PI_2;

const kCameraSensivity: f32 = 0.005;
const kCameraSpeed: f32 = 2.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: (1280.0, 720.0).into(),
                title: "Bevy Editor Example".to_string(),
                cursor_options: CursorOptions {
                    grab_mode: CursorGrabMode::Confined,
                    visible: false,
                    ..Default::default()
                },
                ..Default::default()
            }),
            ..Default::default()
        }))
        .add_plugins(EguiPlugin {
            enable_multipass_for_primary_context: true,
        })
        .add_plugins(WorldInspectorPlugin::new())
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                animation_loaded,
                asset_loaded,
                camera_movement_system,
                update_camera_info_text,
                animation_control,
                config_system,
            ),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let skybox_handle = asset_server.load("cubemaps/hills/map.png");
    let player = commands
        .spawn((
            Camera3d {
                ..Default::default()
            },
            Transform::from_xyz(0.0, 1.5, 3.0).looking_at(Vec3::ZERO, Vec3::Y),
            Skybox {
                image: skybox_handle.clone(),
                brightness: 1000.0,
                ..default()
            },
            MovableCamera,
            Name::new("Player"),
        ))
        .id();

    commands.spawn(DirectionalLight {
        ..Default::default()
    });

    // magnum-pistol/scene.glt:
    // - 0 - full
    // - 1 - fire
    // - 2 - reload
    let (graph, index) = AnimationGraph::from_clip(
        asset_server
            .load(GltfAssetLabel::Animation(1).from_asset("models/magnum-pistol/scene.gltf")),
    );
    let graph_handle = graphs.add(graph);
    commands.insert_resource(Animations {
        graph_handle,
        index,
    });

    let model_scene =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/pbr-target/scene.gltf"));
    commands.spawn((
        SceneRoot(model_scene),
        Transform {
            scale: Vec3::splat(1.0),
            ..Default::default()
        },
        Name::new("BoomBox"),
    ));

    let pistol_scene =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/magnum-pistol/scene.gltf"));
    commands.entity(player).with_child((
        SceneRoot(pistol_scene),
        Transform {
            scale: Vec3::splat(0.01),
            translation: Vec3::new(0.125, -0.1, -0.5),
            rotation: Quat::from_rotation_y(FRAC_PI_2),
            ..Default::default()
        },
        RightHandGun,
        Name::new("Gun"),
    ));

    // Spawn a UI text entity for camera info
    let font = asset_server.load("fonts/default.otf");
    commands.spawn((
        Text::new(
            "Camera position: (0.00, 0.00, 0.00), direction: (0.00, 0.00, -1.00)".to_string(),
        ),
        TextFont {
            font: font.clone(),
            font_size: 10.0,
            ..default()
        },
        CameraInfoText,
    ));

    commands.spawn((
        Text::new(
            "Control:\n P - play\n O - edit\n WASDRF - fly\n SPACE - control animation\n ESC - exit".to_string(),
        ),
        TextFont {
            font: font.clone(),
            font_size: 20.0,
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(5.0),
            right: Val::Px(5.0),
            ..default()
        },
    ));

    commands.insert_resource(Cubemap {
        is_loaded: false,
        image_handle: skybox_handle,
    });

    commands.insert_resource(EditorConfig {
        mode: EditorMode::Play,
    });

    print!("Setup done\n");
}

#[derive(Component)]
struct MovableCamera;

#[derive(Component)]
struct CameraInfoText;

#[derive(Component)]
struct RightHandGun;

#[derive(Resource)]
struct Cubemap {
    is_loaded: bool,
    image_handle: Handle<Image>,
}

#[derive(PartialEq)]
enum EditorMode {
    Edit,
    Play,
}

#[derive(Resource)]
struct EditorConfig {
    mode: EditorMode,
}

#[derive(Resource)]
struct Animations {
    graph_handle: Handle<AnimationGraph>,
    index: AnimationNodeIndex,
}

fn asset_loaded(
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut cubemap: ResMut<Cubemap>,
) {
    if !cubemap.is_loaded && asset_server.load_state(&cubemap.image_handle).is_loaded() {
        let image = images.get_mut(&cubemap.image_handle).unwrap();
        image.reinterpret_stacked_2d_as_array(6);
        image.texture_view_descriptor = Some(TextureViewDescriptor {
            dimension: Some(TextureViewDimension::Cube),
            ..default()
        });
        cubemap.is_loaded = true;
        print!("Cubemap is set\n");
    }
}

fn animation_loaded(
    mut commands: Commands,
    animations: Res<Animations>,
    mut players: Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
) {
    for (entity, mut player) in &mut players {
        let mut transitions = AnimationTransitions::new();

        // Make sure to start the animation via the `AnimationTransitions`
        // component. The `AnimationTransitions` component wants to manage all
        // the animations and will get confused if the animations are started
        // directly via the `AnimationPlayer`.
        transitions
            .play(&mut player, animations.index, std::time::Duration::ZERO)
            .repeat();
        player.pause_all();

        commands
            .entity(entity)
            .insert(AnimationGraphHandle(animations.graph_handle.clone()))
            .insert(transitions);
        print!("Animation is set\n");
    }
}
fn camera_movement_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    accumulated_mouse_motion: Res<AccumulatedMouseMotion>,
    mut query: Query<&mut Transform, With<MovableCamera>>,
    time: Res<Time>,
    config: Res<EditorConfig>,
) {
    if config.mode == EditorMode::Play {
        let mut direction = Vec3::ZERO;
        let speed = kCameraSpeed;
        if keyboard_input.pressed(KeyCode::KeyS) {
            direction.z -= 1.0;
        }
        if keyboard_input.pressed(KeyCode::KeyW) {
            direction.z += 1.0;
        }
        if keyboard_input.pressed(KeyCode::KeyA) {
            direction.x -= 1.0;
        }
        if keyboard_input.pressed(KeyCode::KeyD) {
            direction.x += 1.0;
        }
        if keyboard_input.pressed(KeyCode::KeyR) {
            direction.y += 1.0;
        }
        if keyboard_input.pressed(KeyCode::KeyF) {
            direction.y -= 1.0;
        }
        if direction != Vec3::ZERO {
            direction = direction.normalize();
        }

        for mut transform in &mut query {
            let rotation_delta = accumulated_mouse_motion.delta;
            if rotation_delta != Vec2::ZERO {
                let delta_yaw = -rotation_delta.x * kCameraSensivity;
                let delta_pitch = -rotation_delta.y * kCameraSensivity;
                let (yaw, pitch, roll) = transform.rotation.to_euler(EulerRot::YXZ);
                let yaw = yaw + delta_yaw;
                const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;
                let pitch = (pitch + delta_pitch).clamp(-PITCH_LIMIT, PITCH_LIMIT);
                transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
            }
            let forward = transform.forward();
            let right = transform.right();
            let up = transform.up();
            let movement = right * direction.x + up * direction.y + forward * direction.z;
            transform.translation += movement * speed * time.delta_secs();
        }
    }
}

fn update_camera_info_text(
    camera_query: Query<&Transform, With<MovableCamera>>,
    mut text_query: Query<&mut Text, With<CameraInfoText>>,
) {
    if let (Ok(transform), Ok(mut text)) = (camera_query.single(), text_query.single_mut()) {
        let pos = transform.translation;
        let dir = transform.forward();
        text.0 = format!(
            "Camera position: ({:.2}, {:.2}, {:.2}), direction: ({:.2}, {:.2}, {:.2})",
            pos.x, pos.y, pos.z, dir.x, dir.y, dir.z
        );
    }
}

fn animation_control(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut animation_players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    animations: Res<Animations>,
) {
    for (mut player, mut transitions) in &mut animation_players {
        if keyboard_input.just_pressed(KeyCode::Space) {
            let Some((&playing_animation_index, _)) = player.playing_animations().next() else {
                continue;
            };

            let playing_animation = player.animation_mut(playing_animation_index).unwrap();
            if playing_animation.is_paused() {
                playing_animation.resume();
            } else {
                playing_animation.pause();
            }
        }
    }
}

fn config_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut app_exit_events: EventWriter<bevy::app::AppExit>,
    mut config: ResMut<EditorConfig>,
    mut windows: Query<&mut Window>,
) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        app_exit_events.write(bevy::app::AppExit::default());
    }
    if keyboard_input.just_pressed(KeyCode::KeyO) {
        config.mode = EditorMode::Edit;
        if let Ok(mut window) = windows.single_mut() {
            window.cursor_options.visible = true;
        }
    }
    if keyboard_input.just_pressed(KeyCode::KeyP) {
        config.mode = EditorMode::Play;
        if let Ok(mut window) = windows.single_mut() {
            window.cursor_options.visible = false;
        }
    }
}
