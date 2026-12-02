use serde::Deserialize;
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Clone, Debug, Deserialize)]
pub struct Animation {
    pub id: u32,
    pub states: BTreeMap<String, u32>,
    #[serde(default)]
    pub labels: BTreeMap<String, u32>,
    #[serde(default)]
    pub registration: BTreeMap<String, [f32; 4]>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Background {
    pub id: u32,
    pub file: String,
    pub origin: [f32; 2],
}

#[derive(Clone, Debug, Deserialize)]
pub struct Glyph {
    pub id: u32,
    pub rect: [f32; 6],
    pub advance: f32,
    pub width: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct UiImage {
    pub file: String,
    pub origin: [f32; 2],
}

#[derive(Clone, Debug, Deserialize)]
pub struct Presentation {
    pub body_font: String,
    pub body_font_id: u32,
    pub body_size: f32,
    pub body_line_height: f32,
    pub info_color: [u8; 4],
    pub info_width: f32,
    pub glyph_atlas: String,
    pub glyphs: BTreeMap<String, Glyph>,
    pub images: BTreeMap<String, UiImage>,
    pub panels: BTreeMap<String, u32>,
    pub transport_frames: u32,
    pub popup_motion: Vec<[f32; 2]>,
    pub info_motion: Vec<[f32; 2]>,
}

#[derive(Deserialize)]
pub struct Metadata {
    pub images: BTreeMap<String, [f32; 6]>,
    pub animations: BTreeMap<String, Animation>,
    pub links: BTreeMap<String, u32>,
    #[serde(default)]
    pub backgrounds: BTreeMap<String, Background>,
    #[serde(default)]
    pub presentation: Option<Presentation>,
}

pub struct Assets {
    pub root: PathBuf,
    pub metadata: Metadata,
    pub atlas: image::RgbaImage,
}

pub struct SpriteGeometry {
    pub source: [f32; 6],
    pub bounds: [f32; 4],
    pub flip_x: bool,
    pub flip_y: bool,
}

pub fn asset_root() -> PathBuf {
    if let Some(path) = std::env::var_os("TOXIC2_ASSETS") {
        return PathBuf::from(path);
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        let path = parent.join("assets").join("toxic2");
        if path.join("art.json").exists() {
            return path;
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("assets")
        .join("toxic2")
}

impl Assets {
    pub fn frame_count(&self, name: &str, state: &str) -> u32 {
        let Some(a) = self.metadata.animations.get(name) else {
            return 1;
        };
        let id = a
            .states
            .get(state)
            .or_else(|| a.states.get("default"))
            .or_else(|| a.states.get("normal"))
            .copied()
            .unwrap_or(a.id);
        let prefix = format!("sprite/{id}/");
        let count = self
            .metadata
            .images
            .range(prefix.clone()..)
            .take_while(|(key, _)| key.starts_with(&prefix))
            .count() as u32;
        if id != a.id {
            return count.max(1);
        }
        let start = a
            .labels
            .get(state)
            .or_else(|| a.labels.get("normal"))
            .copied()
            .unwrap_or(1);
        let end = a
            .labels
            .values()
            .filter(|n| **n > start)
            .copied()
            .min()
            .unwrap_or(count + 1);
        end.saturating_sub(start).max(1)
    }

    pub fn registration(&self, name: &str, state: &str) -> [f32; 4] {
        self.metadata
            .animations
            .get(name)
            .and_then(|a| {
                a.registration
                    .get(state)
                    .or_else(|| a.registration.get("default"))
                    .or_else(|| a.registration.get("normal"))
            })
            .copied()
            .unwrap_or([0.0, 0.0, 1.0, 1.0])
    }

    pub fn sprite_geometry(
        &self,
        name: &str,
        state: &str,
        frame: u32,
        flip: bool,
    ) -> Option<SpriteGeometry> {
        let mirrored = state.strip_suffix("_right").map(|s| format!("{s}_left"));
        let (state, flip) = if flip
            && let Some(left) = mirrored.as_deref()
            && self
                .metadata
                .animations
                .get(name)
                .is_some_and(|a| a.states.contains_key(left))
        {
            (left, false)
        } else {
            (state, flip)
        };
        let r = self.sprite(name, state, frame)?;
        let [tx, ty, sx, sy] = self.registration(name, state);
        let width = r[2] * sx.abs();
        let height = r[3] * sy.abs();
        let x = tx + if sx < 0.0 { r[4] + r[2] } else { r[4] } * sx;
        let y = ty + if sy < 0.0 { r[5] + r[3] } else { r[5] } * sy;
        Some(SpriteGeometry {
            source: r,
            bounds: [if flip { -x - width } else { x }, y, width, height],
            flip_x: flip ^ (sx < 0.0),
            flip_y: sy < 0.0,
        })
    }

    pub fn load() -> Result<Self, String> {
        Self::load_from(asset_root())
    }

    pub fn load_from(root: PathBuf) -> Result<Self, String> {
        let metadata = serde_json::from_slice(
            &std::fs::read(root.join("art.json")).map_err(|e| format!("art.json: {e}"))?,
        )
        .map_err(|e| format!("art.json: {e}"))?;
        let atlas = image::open(root.join("atlas.png"))
            .map_err(|e| format!("atlas.png: {e}"))?
            .into_rgba8();
        Ok(Self {
            root,
            metadata,
            atlas,
        })
    }

    pub fn sprite(&self, name: &str, state: &str, frame: u32) -> Option<[f32; 6]> {
        if let Some(rect) = self.metadata.images.get(name) {
            return Some(*rect);
        }
        let anim = self.metadata.animations.get(name);
        let id = anim
            .and_then(|a| {
                a.states
                    .get(state)
                    .copied()
                    .or_else(|| a.states.get("default").copied())
                    .or_else(|| a.states.get("normal").copied())
                    .or(Some(a.id))
            })
            .or_else(|| self.metadata.links.get(name).copied())?;
        let prefix = format!("sprite/{id}/");
        let count = self
            .metadata
            .images
            .range(prefix.clone()..)
            .take_while(|(k, _)| k.starts_with(&prefix))
            .count() as u32;
        let frame = if let Some(a) = anim
            && id == a.id
        {
            let start = a
                .labels
                .get(state)
                .or_else(|| a.labels.get("normal"))
                .copied()
                .unwrap_or(1);
            let end = a
                .labels
                .values()
                .filter(|v| **v > start)
                .copied()
                .min()
                .unwrap_or(count + 1);
            start + frame % (end - start).max(1)
        } else {
            frame % count.max(1) + 1
        };
        self.metadata
            .images
            .get(&format!("{prefix}{frame}"))
            .copied()
    }

    pub fn pixel(&self, art: [f32; 6], x: usize, y: usize) -> [u8; 4] {
        if x >= art[2] as usize || y >= art[3] as usize {
            return [0; 4];
        }
        self.atlas
            .get_pixel(art[0] as u32 + x as u32, art[1] as u32 + y as u32)
            .0
    }
}
