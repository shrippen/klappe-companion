//! The fixed choices of the sheet. Each has a stable text key (`key`) the UI looks up;
//! no text lives here. `export` is the word `take.yaml` uses (LF-71, German like 6.1).

use serde::{Deserialize, Serialize};

/// Lens optics (LF-30).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Optik {
    Spherical,
    Anamorphic133,
    Anamorphic2,
    /// The squeeze is the setup's or lens's own `squeeze` value.
    CustomSqueeze,
}

impl Optik {
    pub const ALL: [Optik; 4] = [
        Optik::Spherical,
        Optik::Anamorphic133,
        Optik::Anamorphic2,
        Optik::CustomSqueeze,
    ];

    pub fn key(&self) -> &'static str {
        match self {
            Optik::Spherical => "vfx.optics.spherical",
            Optik::Anamorphic133 => "vfx.optics.anamorphic_133",
            Optik::Anamorphic2 => "vfx.optics.anamorphic_2",
            Optik::CustomSqueeze => "vfx.optics.custom_squeeze",
        }
    }

    /// Squeeze factor; `own` is used for `CustomSqueeze`. `None` for spherical.
    pub fn squeeze(&self, own: Option<f64>) -> Option<f64> {
        match self {
            Optik::Spherical => None,
            Optik::Anamorphic133 => Some(1.33),
            Optik::Anamorphic2 => Some(2.0),
            Optik::CustomSqueeze => own,
        }
    }
}

/// Camera movement (LF-31).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bewegung {
    Tripod,
    Hand,
    Gimbal,
    Dolly,
    Crane,
    Pan,
}

impl Bewegung {
    pub const ALL: [Bewegung; 6] = [
        Bewegung::Tripod,
        Bewegung::Hand,
        Bewegung::Gimbal,
        Bewegung::Dolly,
        Bewegung::Crane,
        Bewegung::Pan,
    ];

    pub fn key(&self) -> &'static str {
        match self {
            Bewegung::Tripod => "vfx.movement.tripod",
            Bewegung::Hand => "vfx.movement.hand",
            Bewegung::Gimbal => "vfx.movement.gimbal",
            Bewegung::Dolly => "vfx.movement.dolly",
            Bewegung::Crane => "vfx.movement.crane",
            Bewegung::Pan => "vfx.movement.pan",
        }
    }

    pub fn export(&self) -> &'static str {
        match self {
            Bewegung::Tripod => "stativ",
            Bewegung::Hand => "hand",
            Bewegung::Gimbal => "gimbal",
            Bewegung::Dolly => "dolly",
            Bewegung::Crane => "kran",
            Bewegung::Pan => "schwenk",
        }
    }
}

/// Hero colour profile (LF-30): N-Log or a free text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "name", rename_all = "snake_case")]
pub enum Profil {
    NLog,
    Custom(String),
}

impl Profil {
    pub fn key(&self) -> &'static str {
        match self {
            Profil::NLog => "vfx.profile.nlog",
            Profil::Custom(_) => "vfx.profile.custom",
        }
    }

    /// The `farbraum` value; `None` for an empty free text.
    pub fn export(&self) -> Option<String> {
        match self {
            Profil::NLog => Some("N-Log N-Gamut".to_string()),
            Profil::Custom(text) if text.trim().is_empty() => None,
            Profil::Custom(text) => Some(text.clone()),
        }
    }
}

/// Osmo 360 profile (LF-32).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OsmoProfil {
    DLogM,
    Normal,
}

impl OsmoProfil {
    pub const ALL: [OsmoProfil; 2] = [OsmoProfil::DLogM, OsmoProfil::Normal];

    pub fn key(&self) -> &'static str {
        match self {
            OsmoProfil::DLogM => "vfx.osmo_profile.dlogm",
            OsmoProfil::Normal => "vfx.osmo_profile.normal",
        }
    }

    pub fn export(&self) -> &'static str {
        match self {
            OsmoProfil::DLogM => "DJI D-Log M (gemessen)",
            OsmoProfil::Normal => "DJI normal",
        }
    }
}

/// Which Osmo lens sees the focus ring (LF-32).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OsmoObjektiv {
    Front,
    Back,
}

impl OsmoObjektiv {
    pub const ALL: [OsmoObjektiv; 2] = [OsmoObjektiv::Front, OsmoObjektiv::Back];

    pub fn key(&self) -> &'static str {
        match self {
            OsmoObjektiv::Front => "vfx.osmo_lens.front",
            OsmoObjektiv::Back => "vfx.osmo_lens.back",
        }
    }

    /// 0 front, 1 back (6.1).
    pub fn export(&self) -> u8 {
        match self {
            OsmoObjektiv::Front => 0,
            OsmoObjektiv::Back => 1,
        }
    }
}

/// Focus ring kind (LF-33).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FokusringArt {
    Band,
    Engraved,
}

impl FokusringArt {
    pub const ALL: [FokusringArt; 2] = [FokusringArt::Band, FokusringArt::Engraved];

    pub fn key(&self) -> &'static str {
        match self {
            FokusringArt::Band => "vfx.ring_kind.band",
            FokusringArt::Engraved => "vfx.ring_kind.engraved",
        }
    }

    pub fn export(&self) -> &'static str {
        match self {
            FokusringArt::Band => "band",
            FokusringArt::Engraved => "graviert",
        }
    }
}

/// What the ring band is printed on (LF-33).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Traeger {
    Tape,
    Paper,
}

impl Traeger {
    pub const ALL: [Traeger; 2] = [Traeger::Tape, Traeger::Paper];

    pub fn key(&self) -> &'static str {
        match self {
            Traeger::Tape => "vfx.carrier.tape",
            Traeger::Paper => "vfx.carrier.paper",
        }
    }

    pub fn export(&self) -> &'static str {
        match self {
            Traeger::Tape => "tape",
            Traeger::Paper => "papier",
        }
    }
}

/// What the VFX is about. One set serves the setup's tasks (LF-10) and the take's
/// tasks with frames (LF-40).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VfxArt {
    Ghost,
    Object,
    Splat,
}

impl VfxArt {
    pub const ALL: [VfxArt; 3] = [VfxArt::Ghost, VfxArt::Object, VfxArt::Splat];

    pub fn key(&self) -> &'static str {
        match self {
            VfxArt::Ghost => "vfx.art.ghost",
            VfxArt::Object => "vfx.art.object",
            VfxArt::Splat => "vfx.art.splat",
        }
    }

    pub fn export(&self) -> &'static str {
        match self {
            VfxArt::Ghost => "geist",
            VfxArt::Object => "objekt",
            VfxArt::Splat => "splat",
        }
    }
}

/// The sections that show a progress (LF-60).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    Scan,
    Hdri,
    Rig,
    Witness,
    FocusRing,
    Takes,
    AfterShoot,
}

impl Section {
    pub const ALL: [Section; 7] = [
        Section::Scan,
        Section::Hdri,
        Section::Rig,
        Section::Witness,
        Section::FocusRing,
        Section::Takes,
        Section::AfterShoot,
    ];

    pub fn key(&self) -> &'static str {
        match self {
            Section::Scan => "vfx.section.scan",
            Section::Hdri => "vfx.section.hdri",
            Section::Rig => "vfx.section.rig",
            Section::Witness => "vfx.section.witness",
            Section::FocusRing => "vfx.section.focus_ring",
            Section::Takes => "vfx.section.takes",
            Section::AfterShoot => "vfx.section.after_shoot",
        }
    }
}
