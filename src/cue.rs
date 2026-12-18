//! One-shot audio events shared by the simulation and desktop mixer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cue {
    Shot(usize),
    Reload,
    Switch,
    Impact,
    Strike,
    Blast,
    Step,
    Menu,
    Boss,
    Victory,
    Outcry,
}
impl Cue {
    pub fn volume(self, settings: &[u8; 20]) -> f32 {
        let channel = match self {
            Self::Boss | Self::Victory => 1,
            Self::Step => 3,
            _ => 2,
        };
        f32::from(settings[0]) * f32::from(settings[channel]) / 100.
    }
}
