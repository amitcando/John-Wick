use super::*;
use Screen::*;
pub fn button(p: Vec2, click: bool) -> bool {
    let hot = p.distance(vec2(910., 48.)) <= 24.;
    draw_circle(910., 48., 23., c(if hot { GOLD } else { INK }));
    draw_circle_lines(910., 48., 23., 3., c(GOLD));
    label(902., 59., 36., "?", if hot { INK } else { GOLD });
    if hot {
        label(735., 55., 18., "HELP / ABOUT", GOLD)
    }
    hot && click
}
pub fn panel(screen: Screen, back: Screen, p: Vec2, click: bool, s: &Settings) -> Option<Screen> {
    let how = screen == Help;
    draw_rectangle(40., 35., 880., 466., Color::new(0.025, 0.03, 0.06, 0.97));
    for (i, name) in ["HOW TO PLAY", "ABOUT", "BACK"].iter().enumerate() {
        let x = [78., 366., 778.][i];
        let hot = Rect::new(x - 12., 55., [230., 146., 102.][i], 52.).contains(p);
        let active = if how { i == 0 } else { i == 1 };
        label(x, 91., 29., name, if hot || active { GOLD } else { SILVER });
        if active {
            boxel(x, 102., if how { 171. } else { 77. }, 2., GOLD)
        }
        if hot && click {
            return Some([Help, About, back][i]);
        }
    }
    let k = &s.keys;
    if how {
        for (j, row) in [
            format!(
                "Move   {} {} {} {}     Auto-aim nearest clear target    Fire   LMB / J",
                k[0], k[1], k[2], k[3]
            ),
            format!(
                "Manual aim   Right click / arrows     Reload   {}     Roll   {}",
                k[4], k[5]
            ),
            format!("Sprint   {}     Crouch   {}", k[6], k[7]),
            format!(
                "Melee   {}     Grenade   {}     Switch   {}",
                k[9], k[11], k[10]
            ),
            format!(
                "Slots   {} {} {} {}     Inventory   Tab     Pause   Esc",
                k[12], k[13], k[14], k[15]
            ),
            format!("Enter   Exit through door      {}   Salvage ammo", k[8]),
            "Clear guards first. In stealth areas, slip away unseen.".into(),
            "Walk over supplies to heal. Roll away from attack lines.".into(),
            "Pause to save the sector start on Story, Normal or Hard.".into(),
            "Protect your dog. Two hits trigger 6s of rage (+50%).".into(),
        ]
        .iter()
        .enumerate()
        {
            label(
                78.,
                142. + j as f32 * 32.,
                22.,
                row,
                if j == 5 { GOLD } else { SILVER },
            )
        }
    } else {
        label(78., 164., 40., "JOHN WICK", GOLD);
        for (j, row) in [
            "An offline tactical shooter by amitcando.",
            "",
            "A false death certificate leads retired operative Elias Vale",
            "to a scheme that could erase two hundred families.",
            "Follow Mira's signal across six chapters to expose Meridian.",
            "",
            "An independent story with original characters and music.",
            "No affiliation with the film series.",
        ]
        .iter()
        .enumerate()
        {
            label(78., 207. + j as f32 * 31., 22., row, SILVER)
        }
    }
    label(
        78.,
        476.,
        18.,
        "Left / Right   Change tab       Esc   Back       F1   Help",
        GOLD,
    );
    None
}
