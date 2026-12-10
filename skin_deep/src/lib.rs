//! Skin Deep - A Horizon mod that transforms the player into voxel forms cut from their skin texture.
//!
//! Forms: Swarm, Cube, Slime, Block, Water Puddle, Mob, Boat

mod player_form;
mod voxel_render;

use mod_api::{
    self,
    prelude::*,
    BlockEntityDrawContext,
    ClientHost,
    ClientModifiers,
    ComputeFovEvent,
    ComputeFovModifierEvent,
    EntityRef,
    EntitySizeEvent,
    EntityTickPreEvent,
    HiddenParts,
    Hooks,
    HumanoidPart,
    InputKeyEvent,
    KeyConflictContext,
    KeyRegistration,
    LevelRandomHost,
    LivingIncomingDamageEvent,
    MobRender,
    PlayerInputEvent,
    PlayerRender,
    PlayerTickPreEvent,
    Registrar,
    RegistrationContext,
    RenderPlayerPostEvent,
    RenderPlayerPreEvent,
    ServerHost,
    SettingSpec,
    SettingError,
    Text,
    AttributeModifierOperation,
};
use parking_lot::RwLock;
use smallvec::SmallVec;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::player_form::PlayerForm;
use crate::voxel_render::{VoxelModels, render_voxel_form};

/// Global state for the mod
struct ModState {
    /// Current form for each player (by entity ID)
    player_forms: RwLock<hashbrown::HashMap<u32, PlayerForm>>,
    /// Animation tick counter
    animation_tick: AtomicU64,
    /// Pre-generated voxel models
    voxel_models: VoxelModels,
}

impl Default for ModState {
    fn default() -> Self {
        Self {
            player_forms: Default::default(),
            animation_tick: AtomicU64::new(0),
            voxel_models: VoxelModels::new(),
        }
    }
}

static MOD_STATE: parking_lot::OnceLock<ModState> = parking_lot::OnceLock::new();

fn state() -> &'static ModState {
    MOD_STATE.get_or_init(ModState::default)
}

/// Get the current form for a player entity
fn get_form(entity_id: u32) -> PlayerForm {
    state()
        .player_forms
        .read()
        .get(&entity_id)
        .copied()
        .unwrap_or_default()
}

/// Set the current form for a player entity
fn set_form(entity_id: u32, form: PlayerForm) {
    state().player_forms.write().insert(entity_id, form);
}

/// The mod entry point
#[derive(Default)]
struct SkinDeepMod;

#[mod_api::horizon_mod]
impl Hooks for SkinDeepMod {
    /// Register keybinds, settings, and other mod declarations
    fn register(&self, registrar: &mut dyn Registrar, _cx: &RegistrationContext) {
        // Register the form cycle keybind (G by default)
        let keybind = KeyRegistration::new("skin_deep:cycle_form", "key.keyboard.g")
            .label("key.skin_deep.cycle_form")
            .category("key.categories.skin_deep")
            .context(KeyConflictContext::Gameplay);
        registrar.register_key_mapping(keybind);

        // Register reverse cycle keybind (Shift+G)
        let keybind_rev = KeyRegistration::new("skin_deep:cycle_form_reverse", "key.keyboard.g")
            .label("key.skin_deep.cycle_form_reverse")
            .category("key.categories.skin_deep")
            .context(KeyConflictContext::Gameplay)
            .modifiers(ClientModifiers::SHIFT);
        registrar.register_key_mapping(keybind_rev);

        // Register a setting to show current form
        let _ = registrar.register_setting(SettingSpec::builder("skin_deep:current_form")
            .name("Current Form")
            .description("The current Skin Deep form")
            .enum_setting(&["Normal", "Swarm", "Cube", "Slime", "Block", "Water Puddle", "Mob", "Boat"])
            .build());
    }

    /// Handle player tick - apply movement physics for current form
    fn player_tick_pre(&self, host: HostSide<'_>, event: &mut PlayerTickPreEvent) {
        let HostSide::Server(host) = host else { return };
        let entity_id = event.entity;

        // Get the player's current form
        let form = get_form(entity_id);

        if form == PlayerForm::Normal {
            return;
        }

        // Apply form-specific physics via attribute modifiers
        if let Some(player) = host.player(EntityRef::new(entity_id)) {
            // Apply attribute modifiers for this form
            for (attr_id, amount, operation) in form.attribute_modifiers() {
                if let Some(attr) = player.attribute(host, &attr_id) {
                    let modifier = mod_api::AttributeModifier {
                        id: format!("skin_deep:{}", attr_id).into(),
                        amount,
                        operation,
                    };
                    let _ = attr.add_transient_modifier(host, modifier);
                }
            }

            // Wall climbing for slime form - handled by step_height attribute
            // Fall damage immunity - handled in living_incoming_damage hook
            // Boat form - disable jumping via jump_boost = 0
        }
    }

    /// Handle entity tick for animation updates
    fn entity_tick_pre(&self, _host: &mut dyn ServerHost, event: &mut EntityTickPreEvent) -> Flow {
        // Update animation tick
        state().animation_tick.fetch_add(1, Ordering::Relaxed);
        Flow::Continue
    }

    /// Modify entity hitbox based on current form
    fn entity_size(&self, _host: &dyn Host, event: &mut EntitySizeEvent) {
        // Only modify player hitboxes
        if event.kind != "minecraft:player" {
            return;
        }

        let form = get_form(event.entity.id());
        if form == PlayerForm::Normal {
            return;
        }

        let hitbox = form.hitbox();
        event.size[0] = hitbox[0]; // width
        event.size[1] = hitbox[1]; // height
        event.size[2] = hitbox[2]; // depth
    }

    /// Handle incoming damage - cancel fall damage for certain forms
    fn living_incoming_damage(
        &self,
        _host: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        // Only handle players
        if event.kind != "minecraft:player" {
            return Flow::Continue;
        }

        let form = get_form(event.entity.id());
        if form == PlayerForm::Slime || form == PlayerForm::Water {
            // Check if damage is fall damage
            if event.source == "minecraft:fall" {
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    /// Handle player input - detect keybind for form cycling
    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) -> Flow {
        if event.pressed {
            let action_id = event.action.as_str();

            if action_id == "skin_deep:cycle_form" {
                if let Some(player) = host.local_player() {
                    let entity_id = player.entity().id();
                    let current = get_form(entity_id);
                    let next = current.next();
                    set_form(entity_id, next);

                    // Send notification to player
                    let _ = player.tell(host, Text::literal(format!(
                        "§eSkin Deep: §rForm changed to §6{}", next.name()
                    )));
                }
                return Flow::Cancel;
            }

            if action_id == "skin_deep:cycle_form_reverse" {
                if let Some(player) = host.local_player() {
                    let entity_id = player.entity().id();
                    let current = get_form(entity_id);
                    let prev = current.prev();
                    set_form(entity_id, prev);

                    let _ = player.tell(host, Text::literal(format!(
                        "§eSkin Deep: §rForm changed to §6{}", prev.name()
                    )));
                }
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    /// Cancel vanilla player rendering and render our voxel form instead
    fn render_player_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut RenderPlayerPreEvent<'_>,
    ) -> Flow {
        let entity_id = event.player.id;

        // Only render custom forms for players with non-normal forms
        let form = get_form(entity_id);
        if form == PlayerForm::Normal {
            return Flow::Continue;
        }

        // Hide all vanilla model parts
        event.hidden.hide(HumanoidPart::Head);
        event.hidden.hide(HumanoidPart::Body);
        event.hidden.hide(HumanoidPart::RightArm);
        event.hidden.hide(HumanoidPart::LeftArm);
        event.hidden.hide(HumanoidPart::RightLeg);
        event.hidden.hide(HumanoidPart::LeftLeg);
        event.hidden.hide(HumanoidPart::Hat);
        event.hidden.hide(HumanoidPart::RightArmHat);
        event.hidden.hide(HumanoidPart::LeftArmHat);
        event.hidden.hide(HumanoidPart::RightLegHat);
        event.hidden.hide(HumanoidPart::LeftLegHat);
        event.hidden.hide(HumanoidPart::BodyHat);
        event.hidden.hide(HumanoidPart::Cape);

        // Render our custom voxel form
        render_voxel_form(
            event.draw,
            form,
            event.player,
            event.who,
            &state().voxel_models,
        );

        // Cancel vanilla rendering
        Flow::Cancel
    }

    /// Post-render hook (for any cleanup or additional effects)
    fn render_player_post(
        &self,
        _host: &dyn ClientHost,
        _event: &mut RenderPlayerPostEvent<'_>,
    ) {
        // Could add particle effects here for certain forms
    }

    /// Modify FOV for certain forms (e.g., boat form wider FOV)
    fn compute_fov(&self, host: &dyn ClientHost, event: &mut ComputeFovEvent) {
        if let Some(player) = host.local_player() {
            let form = get_form(player.entity().id());
            match form {
                PlayerForm::Boat => {
                    event.fov *= 1.2; // Wider FOV for boat
                }
                PlayerForm::Slime => {
                    event.fov *= 0.9; // Slightly narrower for slime
                }
                _ => {}
            }
        }
    }

    /// FOV modifier hook
    fn compute_fov_modifier(&self, host: &dyn ClientHost, event: &mut ComputeFovModifierEvent) {
        if let Some(player) = host.local_player() {
            let form = get_form(player.entity().id());
            match form {
                PlayerForm::Boat => {
                    event.modifier *= 1.1;
                }
                _ => {}
            }
        }
    }
}