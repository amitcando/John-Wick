use bevy_ecs::prelude::*;
use std::path::Path;
pub const CHAPTERS: usize = 6;
pub type Mission = (String, String, String, [String; 3]);
pub type Gun = (String, i32, i32, f32, f32);
#[derive(Resource, Clone)]
pub struct Book {
    pub cards: Vec<(String, bool)>,
    pub endings: Vec<(String, String, String)>,
    pub guns: Vec<Gun>,
    pub modes: Vec<(String, f32, f32, i32)>,
    pub missions: Vec<Mission>,
    pub maps: Vec<Vec<String>>,
}
fn read<T: serde::de::DeserializeOwned>(root: &Path, name: &str) -> Result<T, String> {
    ron::from_str(
        &std::fs::read_to_string(root.join("content").join(name))
            .map_err(|_| format!("Missing {name}"))?,
    )
    .map_err(|_| format!("Invalid {name}"))
}
impl Book {
    pub fn open(root: &Path) -> Result<Self, String> {
        let mut b = Self {
            endings: read(root, "chapters/endings.ron")?,
            cards: read(root, "chapters/chapters.ron")?,
            guns: read(root, "weapons/loadout.ron")?,
            modes: read(root, "difficulty/modes.ron")?,
            missions: read(root, "chapters/chapter_01/chapter.ron")?,
            maps: read(root, "chapters/chapter_01/maps/layouts.ron")?,
        };
        for i in 2..=CHAPTERS {
            let dir = format!("chapters/chapter_{i:02}");
            let more: Vec<Mission> = read(root, &format!("{dir}/chapter.ron"))?;
            let maps: Vec<Vec<String>> = read(root, &format!("{dir}/maps/layouts.ron"))?;
            if more.len() != 5 || maps.len() != 5 {
                return Err("Incomplete chapter".into());
            }
            b.missions.extend(more);
            b.maps.extend(maps);
        }
        if b.cards.len() != CHAPTERS
            || b.endings.len() != CHAPTERS
            || b.cards.iter().any(|c| !c.1 || c.0.is_empty())
            || b.guns.len() != 5
            || b.guns.iter().any(|g| {
                !(1..100).contains(&g.1)
                    || !(1..500).contains(&g.2)
                    || !(0.04..4.).contains(&g.3)
                    || !(0.1..6.).contains(&g.4)
            })
            || b.modes.len() != 5
            || b.modes.iter().any(|m| {
                !(0.1..3.).contains(&m.1) || !(0.2..2.).contains(&m.2) || !(1..20).contains(&m.3)
            })
            || b.missions.len() != CHAPTERS * 5
            || b.maps.len() != CHAPTERS * 5
            || b.maps.iter().any(|rows| {
                rows.len() != 14
                    || rows
                        .iter()
                        .any(|r| r.len() != 30 || !r.bytes().all(|c| b".#c".contains(&c)))
            })
        {
            return Err("Invalid campaign data".into());
        }
        for rows in &b.maps {
            for sector in 0..3 {
                let g = crate::grid(rows, sector);
                if g[crate::GOAL] != b'.' || g[257] != b'.' || g[9 * crate::W + 1] != b'.' {
                    return Err("Blocked entrance or exit".into());
                }
                let f = crate::field(&g, crate::GOAL);
                if f[257] == u16::MAX
                    || f.iter()
                        .enumerate()
                        .filter(|(i, d)| i % 32 > 8 && **d < u16::MAX)
                        .count()
                        < 16
                {
                    return Err("Unreachable objective or spawn".into());
                }
            }
        }
        Ok(b)
    }
}
