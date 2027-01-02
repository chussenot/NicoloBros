//! Textures made from the pixel art at startup, and the few ways they are
//! drawn. Every texture uses nearest-neighbour filtering, so art pixels stay
//! square however far they are scaled.

use macroquad::prelude::{draw_texture_ex, Color, DrawTextureParams, FilterMode, Texture2D, Vec2};

use nicolo_bros::game::{BossKind, Character, Theme};

use super::art::{self, Art, ART_PX};
use super::camera::View;
use super::palette;
use super::pixmap::PixelMap;
use super::world_art as world;

/// One picture on the GPU, and its size in art pixels.
pub struct Sprite {
    texture: Texture2D,
    pub w: f32,
    pub h: f32,
}

impl Sprite {
    /// Uploads a pixel map.
    pub fn from_map(map: &PixelMap) -> Self {
        let texture = Texture2D::from_rgba8(map.width() as u16, map.height() as u16, map.rgba());
        texture.set_filter(FilterMode::Nearest);
        Self {
            texture,
            w: map.width() as f32,
            h: map.height() as f32,
        }
    }

    /// Parses and uploads `art`. A picture that does not parse (a typo the
    /// tests catch) is drawn as a magenta checkerboard instead of stopping
    /// the game.
    pub fn from_art(name: &str, art: Art) -> Self {
        Self::from_art_with(name, art, palette::lookup)
    }

    /// [`Sprite::from_art`] with another palette (a recolour).
    pub fn from_art_with(name: &str, art: Art, lookup: fn(char) -> Option<palette::Rgba>) -> Self {
        let map = PixelMap::parse(art, lookup).unwrap_or_else(|err| {
            eprintln!("sprite {name}: {err}; drawing a placeholder");
            PixelMap::placeholder(
                art.first().map_or(8, |row| row.chars().count()),
                art.len().max(1),
            )
        });
        Self::from_map(&map)
    }

    /// Width and height in world pixels.
    pub fn world_size(&self) -> (f32, f32) {
        (self.w * ART_PX, self.h * ART_PX)
    }

    /// Draws with the top-left at world (`left`, `top`), `sx` x `sy` times
    /// its size, snapped to whole screen pixels on every edge so neighbours
    /// (tiles) never leave a seam.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_world_scaled(
        &self,
        view: &View,
        left: f32,
        top: f32,
        sx: f32,
        sy: f32,
        flip_x: bool,
        colour: Color,
    ) {
        let (w, h) = self.world_size();
        let (x0, y0) = view.to_screen(left, top);
        let (x1, y1) = view.to_screen(left + w * sx, top + h * sy);
        if x1 < 0.0 || y1 < 0.0 || x0 > view.screen_w || y0 > view.screen_h {
            return;
        }
        draw_texture_ex(
            &self.texture,
            x0,
            y0,
            colour,
            DrawTextureParams {
                dest_size: Some(Vec2::new(x1 - x0, y1 - y0)),
                flip_x,
                ..Default::default()
            },
        );
    }

    /// Draws at natural size with the top-left at world (`left`, `top`).
    pub fn draw_world(&self, view: &View, left: f32, top: f32, flip_x: bool, colour: Color) {
        self.draw_world_scaled(view, left, top, 1.0, 1.0, flip_x, colour);
    }

    /// Draws with its bottom-centre at world (`x`, `y`): characters stand on
    /// their `feet()`.
    pub fn draw_at_feet(&self, view: &View, x: f32, y: f32, flip_x: bool, colour: Color) {
        self.draw_at_feet_scaled(view, x, y, 1.0, 1.0, flip_x, colour);
    }

    /// [`Sprite::draw_at_feet`], stretched by `sx`, `sy` about the feet.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_at_feet_scaled(
        &self,
        view: &View,
        x: f32,
        y: f32,
        sx: f32,
        sy: f32,
        flip_x: bool,
        colour: Color,
    ) {
        let (w, h) = self.world_size();
        self.draw_world_scaled(view, x - w * sx * 0.5, y - h * sy, sx, sy, flip_x, colour);
    }

    /// Draws centred on world (`x`, `y`), turned by `angle` radians.
    pub fn draw_turned(&self, view: &View, x: f32, y: f32, angle: f32, colour: Color) {
        let (w, h) = self.world_size();
        let (w, h) = (view.scale(w), view.scale(h));
        let (cx, cy) = view.to_screen(x, y);
        let reach = w + h;
        if cx < -reach || cy < -reach || cx > view.screen_w + reach || cy > view.screen_h + reach {
            return;
        }
        draw_texture_ex(
            &self.texture,
            cx - w * 0.5,
            cy - h * 0.5,
            colour,
            DrawTextureParams {
                dest_size: Some(Vec2::new(w, h)),
                rotation: angle,
                ..Default::default()
            },
        );
    }

    /// Draws in screen space (HUD, menus), `px` screen pixels per art pixel.
    pub fn draw_screen(&self, x: f32, y: f32, px: f32, colour: Color) {
        draw_texture_ex(
            &self.texture,
            x.round(),
            y.round(),
            colour,
            DrawTextureParams {
                dest_size: Some(Vec2::new(self.w * px, self.h * px)),
                ..Default::default()
            },
        );
    }

    /// Draws in screen space at an arbitrary size (backgrounds).
    pub fn draw_screen_sized(&self, x: f32, y: f32, w: f32, h: f32, colour: Color) {
        draw_texture_ex(
            &self.texture,
            x.round(),
            y.round(),
            colour,
            DrawTextureParams {
                dest_size: Some(Vec2::new(w, h)),
                ..Default::default()
            },
        );
    }
}

/// One playable character's frames.
pub struct HeroSprites {
    pub idle: [Sprite; 2],
    pub walk: [Sprite; 4],
    pub run: [Sprite; 3],
    pub skid: Sprite,
    pub jump: Sprite,
    pub fall: Sprite,
    pub hurt: Sprite,
    pub dead: Sprite,
}

impl HeroSprites {
    /// The hero's pictures in the palette `lookup`: Nico's, or Lola's.
    fn load(lookup: fn(char) -> Option<palette::Rgba>) -> Self {
        let s = |name, art| Sprite::from_art_with(name, art, lookup);
        Self {
            idle: [
                s("hero_idle_0", art::HERO_IDLE_0),
                s("hero_idle_1", art::HERO_IDLE_1),
            ],
            walk: [
                s("hero_walk_0", art::HERO_WALK_0),
                s("hero_walk_1", art::HERO_WALK_1),
                s("hero_walk_2", art::HERO_WALK_2),
                s("hero_walk_3", art::HERO_WALK_3),
            ],
            run: [
                s("hero_run_0", art::HERO_RUN_0),
                s("hero_run_1", art::HERO_RUN_1),
                s("hero_run_2", art::HERO_RUN_2),
            ],
            skid: s("hero_skid", art::HERO_SKID),
            jump: s("hero_jump", art::HERO_JUMP),
            fall: s("hero_fall", art::HERO_FALL),
            hurt: s("hero_hurt", art::HERO_HURT),
            dead: s("hero_dead", art::HERO_DEAD),
        }
    }

    /// The frames of `character`.
    pub fn of(sprites: &Sprites, character: Character) -> &HeroSprites {
        match character {
            Character::Nico => &sprites.nico,
            Character::Lola => &sprites.lola,
        }
    }
}

/// The cat's frames in one eye colour.
pub struct CatSprites {
    pub sit: Sprite,
    pub run: [Sprite; 2],
    pub leap: Sprite,
}

impl CatSprites {
    fn load(lookup: fn(char) -> Option<palette::Rgba>) -> Self {
        let s = |name, art| Sprite::from_art_with(name, art, lookup);
        Self {
            sit: s("cat_sit", art::CAT_SIT),
            run: [
                s("cat_run_0", art::CAT_RUN_0),
                s("cat_run_1", art::CAT_RUN_1),
            ],
            leap: s("cat_leap", art::CAT_LEAP),
        }
    }
}

/// The pieces things break into.
pub struct BitSprites {
    pub shell: Sprite,
    pub head: Sprite,
    pub leg: Sprite,
    pub blob: Sprite,
    pub spring: Sprite,
    pub coin: Sprite,
    pub wing: Sprite,
    pub spike: Sprite,
    pub crown: Sprite,
    pub scarf_nico: Sprite,
    pub scarf_lola: Sprite,
}

impl BitSprites {
    fn load() -> Self {
        let s = Sprite::from_art;
        Self {
            shell: s("bit_shell", art::BIT_SHELL),
            head: s("bit_head", art::BIT_HEAD),
            leg: s("bit_leg", art::BIT_LEG),
            blob: s("bit_blob", art::BIT_BLOB),
            spring: s("bit_spring", art::BIT_SPRING),
            coin: s("bit_coin", art::BIT_COIN),
            wing: s("bit_wing", world::BIT_WING),
            spike: s("bit_spike", world::BIT_SPIKE),
            crown: s("bit_crown", world::BIT_CROWN),
            scarf_nico: s("bit_scarf", art::BIT_SCARF),
            scarf_lola: Sprite::from_art_with("bit_scarf", art::BIT_SCARF, art::lola_lookup),
        }
    }
}

/// What the levels of one world are built of.
pub struct TileSprites {
    pub ground_top: Sprite,
    pub ground_fill: [Sprite; 2],
    pub brick: Sprite,
    pub one_way: Sprite,
}

impl TileSprites {
    fn load(theme: Theme) -> Self {
        let lookup = palette::theme_lookup(theme);
        let s = |name, art| Sprite::from_art_with(name, art, lookup);
        Self {
            ground_top: s("ground_top", art::GROUND_TOP),
            ground_fill: [
                s("ground_fill_a", art::GROUND_FILL_A),
                s("ground_fill_b", art::GROUND_FILL_B),
            ],
            brick: s("brick", art::BRICK),
            one_way: s("one_way", art::ONE_WAY),
        }
    }
}

/// A boss's two moving frames, and the one it attacks or rests in.
pub struct BossSprites {
    pub walk: [Sprite; 2],
    pub other: Sprite,
}

impl BossSprites {
    fn load(walk: [Art; 2], other: Art) -> Self {
        let s = |art| Sprite::from_art("boss", art);
        Self {
            walk: walk.map(s),
            other: s(other),
        }
    }
}

/// The world map's pictures.
pub struct MapSprites {
    pub tree: Sprite,
    pub peak: Sprite,
    pub water: Sprite,
    pub gate: Sprite,
    pub shut: Sprite,
    pub open: Sprite,
    pub done: Sprite,
    pub star: Sprite,
}

impl MapSprites {
    fn load() -> Self {
        let s = Sprite::from_art;
        Self {
            tree: s("map_tree", world::MAP_TREE),
            peak: s("map_peak", world::MAP_PEAK),
            water: s("map_water", world::MAP_WATER),
            gate: s("map_gate", world::MAP_GATE),
            shut: s("node_shut", world::NODE_SHUT),
            open: s("node_open", world::NODE_OPEN),
            done: s("node_done", world::NODE_DONE),
            star: s("node_star", world::NODE_STAR),
        }
    }
}

/// Every sprite in the game.
pub struct Sprites {
    pub nico: HeroSprites,
    pub lola: HeroSprites,
    /// The cat with its eyes dim, and glowing when it can be called.
    pub cat: CatSprites,
    pub cat_ready: CatSprites,
    pub bits: BitSprites,
    pub walker: [Sprite; 2],
    pub walker_flat: Sprite,
    pub hopper_idle: Sprite,
    pub hopper_crouch: Sprite,
    pub hopper_air: Sprite,
    pub hopper_flat: Sprite,
    pub bat: [Sprite; 2],
    pub bat_flat: Sprite,
    pub hedgehog: [Sprite; 2],
    pub hedgehog_flat: Sprite,
    beetle_king: BossSprites,
    bat_queen: BossSprites,
    spine_king: BossSprites,
    pub map: MapSprites,
    pub coin: [Sprite; 3],
    meadow: TileSprites,
    cave: TileSprites,
    glacier: TileSprites,
    pub ice: Sprite,
    pub spring: Sprite,
    pub cracked: Sprite,
    pub gate: Sprite,
    pub gate_open: Sprite,
    pub bet: Sprite,
    pub dice: [Sprite; 2],
    pub plate: Sprite,
    pub plate_down: Sprite,
    pub spikes: Sprite,
    pub pennant_off: Sprite,
    pub pennant_on: [Sprite; 2],
    pub goal_orb: Sprite,
    pub goal_banner: [Sprite; 2],
    pub heart_full: Sprite,
    pub heart_empty: Sprite,
    pub life: Sprite,
    pub speaker_on: Sprite,
    pub speaker_off: Sprite,
    pub cloud_big: Sprite,
    pub cloud_small: Sprite,
}

impl Sprites {
    /// The tiles of `theme`.
    pub fn tiles(&self, theme: Theme) -> &TileSprites {
        match theme {
            Theme::Meadow => &self.meadow,
            Theme::Cave => &self.cave,
            Theme::Glacier => &self.glacier,
        }
    }

    pub fn boss(&self, kind: BossKind) -> &BossSprites {
        match kind {
            BossKind::Beetle => &self.beetle_king,
            BossKind::Bat => &self.bat_queen,
            BossKind::Hedgehog => &self.spine_king,
        }
    }

    /// Builds every texture. Needs the window (a GL context).
    pub fn load() -> Self {
        let s = Sprite::from_art;
        Self {
            nico: HeroSprites::load(palette::lookup),
            lola: HeroSprites::load(art::lola_lookup),
            cat: CatSprites::load(palette::lookup),
            cat_ready: CatSprites::load(art::cat_ready_lookup),
            bits: BitSprites::load(),
            walker: [s("walker_0", art::WALKER_0), s("walker_1", art::WALKER_1)],
            walker_flat: s("walker_flat", art::WALKER_FLAT),
            hopper_idle: s("hopper_idle", art::HOPPER_IDLE),
            hopper_crouch: s("hopper_crouch", art::HOPPER_CROUCH),
            hopper_air: s("hopper_air", art::HOPPER_AIR),
            hopper_flat: s("hopper_flat", art::HOPPER_FLAT),
            bat: [s("bat_0", world::BAT_0), s("bat_1", world::BAT_1)],
            bat_flat: s("bat_flat", world::BAT_FLAT),
            hedgehog: [
                s("hedgehog_0", world::HEDGEHOG_0),
                s("hedgehog_1", world::HEDGEHOG_1),
            ],
            hedgehog_flat: s("hedgehog_flat", world::HEDGEHOG_FLAT),
            beetle_king: BossSprites::load(
                [world::BEETLE_KING_0, world::BEETLE_KING_1],
                world::BEETLE_KING_0,
            ),
            bat_queen: BossSprites::load(
                [world::BAT_QUEEN_0, world::BAT_QUEEN_1],
                world::BAT_QUEEN_REST,
            ),
            spine_king: BossSprites::load(
                [world::SPINE_KING_0, world::SPINE_KING_1],
                world::SPINE_BALL,
            ),
            map: MapSprites::load(),
            coin: [
                s("coin_0", art::COIN_0),
                s("coin_1", art::COIN_1),
                s("coin_2", art::COIN_2),
            ],
            meadow: TileSprites::load(Theme::Meadow),
            cave: TileSprites::load(Theme::Cave),
            glacier: TileSprites::load(Theme::Glacier),
            ice: s("ice", world::ICE),
            spring: s("spring", world::SPRING),
            cracked: s("cracked", world::CRACKED),
            gate: s("gate", world::GATE),
            bet: s("bet", world::BET),
            dice: [s("dice_0", world::DICE_0), s("dice_1", world::DICE_1)],
            gate_open: s("gate_open", world::GATE_OPEN),
            plate: s("plate", world::PLATE),
            plate_down: s("plate_down", world::PLATE_DOWN),
            spikes: s("spikes", art::SPIKES),
            pennant_off: s("pennant_off", art::PENNANT_OFF),
            pennant_on: [
                s("pennant_on_0", art::PENNANT_ON_0),
                s("pennant_on_1", art::PENNANT_ON_1),
            ],
            goal_orb: s("goal_orb", art::GOAL_ORB),
            goal_banner: [
                s("goal_banner_0", art::GOAL_BANNER_0),
                s("goal_banner_1", art::GOAL_BANNER_1),
            ],
            heart_full: s("heart_full", art::HEART_FULL),
            heart_empty: s("heart_empty", art::HEART_EMPTY),
            life: s("life", art::LIFE),
            speaker_on: s("speaker_on", art::SPEAKER_ON),
            speaker_off: s("speaker_off", art::SPEAKER_OFF),
            cloud_big: s("cloud_big", art::CLOUD_BIG),
            cloud_small: s("cloud_small", art::CLOUD_SMALL),
        }
    }
}
