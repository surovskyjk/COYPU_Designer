//! What the layers are, and the names of the surfaces between them. Neither changes a number: the names say in the words
//! of the trade where a modulus belongs.

use coypu_designer_sheet::language::Language;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a layer is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LayerKind {
    /// Under the subgrade surface, to make weak ground bear more: "podkladní vrstva" of the Czech rules.
    Base,
    /// Between the ballast and the subgrade surface: "konstrukční vrstva" of the Czech rules.
    SubBallast,
    /// The ballast, where the calculation includes it.
    Ballast,
}

/// What lies under the lowest layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum UnderLayers {
    ActiveZone,
    NaturalGround,
    Embankment,
    /// A bridge, a culvert or another structure.
    Structure,
}

/// A surface that has a name of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Surface {
    /// Under the ballast.
    Formation,
    /// Under the sub-ballast layers.
    Subgrade,
    /// Under the base layers.
    UnderBase,
}

impl Surface {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Formation => "Formation",
            Self::Subgrade => "Subgrade surface",
            Self::UnderBase => "Underside of the base layer",
        }
    }

    /// The label of the result that belongs to it.
    pub(crate) const fn equivalent_modulus(self) -> &'static str {
        match self {
            Self::Formation => "Equivalent deformation modulus on the formation",
            Self::Subgrade => "Equivalent deformation modulus on the subgrade surface",
            Self::UnderBase => "Equivalent deformation modulus on the underside of the base layer",
        }
    }

    /// What the modulus under the lowest layer is called there.
    pub(crate) const fn modulus_below(self) -> &'static str {
        match self {
            Self::Formation => "modulus of the formation",
            Self::Subgrade => "modulus of the subgrade surface",
            Self::UnderBase => "modulus under the base layer",
        }
    }
}

/// Whether base layers lie lowest, sub-ballast layers on them and the ballast on top. A layer without a kind fits
/// everywhere.
fn in_order(from_bottom: &[Option<LayerKind>]) -> bool {
    from_bottom.iter().flatten().is_sorted()
}

/// The surfaces from the lowest one, on which the first layer lies, to the top of the last layer. One of them has no
/// name where the kinds do not say it, between two layers of one kind, and everywhere while the layers are not in order.
pub(crate) fn surfaces(
    from_bottom: &[Option<LayerKind>],
    under: Option<UnderLayers>,
) -> Vec<Option<Surface>> {
    let ordered = in_order(from_bottom);
    let name = |i: usize| {
        let on_ground = i == 0;
        let below = if on_ground { None } else { from_bottom[i - 1] };
        // The ballast lies on the last layer, unless the last layer is the ballast or may be it.
        let above = match from_bottom.get(i) {
            Some(kind) => (*kind)?,
            None if on_ground || matches!(below, Some(LayerKind::Base | LayerKind::SubBallast)) => {
                LayerKind::Ballast
            }
            None => return None,
        };
        let on_structure = on_ground && under == Some(UnderLayers::Structure);
        match above {
            LayerKind::Ballast => {
                (below != Some(LayerKind::Ballast) && !on_structure).then_some(Surface::Formation)
            }
            LayerKind::SubBallast => {
                let on_base = below == Some(LayerKind::Base);
                (on_base || (on_ground && !on_structure)).then_some(Surface::Subgrade)
            }
            LayerKind::Base => on_ground.then_some(Surface::UnderBase),
        }
    };
    (0..=from_bottom.len())
        .map(|i| name(i).filter(|_| ordered))
        .collect()
}

/// The names of the surfaces as a page shows them, also of a calculation that is not finished yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ShownSurfaces {
    /// False while the kinds of the layers contradict their order; then no surface has a name.
    pub in_order: bool,
    /// The names, the lowest first: one more than there are layers.
    pub from_bottom: Vec<Option<&'static str>>,
}

impl ShownSurfaces {
    /// Reads what is there already of the input `substructure`.
    pub(crate) fn of(substructure: &Value, language: Language) -> Self {
        fn known<T: for<'de> Deserialize<'de>>(value: &Value) -> Option<T> {
            T::deserialize(value).ok()
        }
        let layers = substructure["layers_from_bottom"].as_array();
        let kinds: Vec<_> = layers
            .into_iter()
            .flatten()
            .map(|layer| known(&layer["kind"]))
            .collect();
        let names = surfaces(&kinds, known(&substructure["under_layers"])).into_iter();
        Self {
            in_order: in_order(&kinds),
            from_bottom: names
                .map(|surface| surface.map(|surface| language.text(surface.name())))
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use LayerKind::{Ballast, Base, SubBallast};
    use Surface::{Formation, Subgrade, UnderBase};

    #[test]
    fn the_surfaces_follow_the_layers() {
        let whole = |kinds: &[LayerKind], under| {
            surfaces(&kinds.iter().copied().map(Some).collect::<Vec<_>>(), under)
        };
        let zone = Some(UnderLayers::ActiveZone);
        assert_eq!(whole(&[SubBallast], zone), [Some(Subgrade), Some(Formation)]);
        assert_eq!(
            whole(&[Base, SubBallast], None),
            [Some(UnderBase), Some(Subgrade), Some(Formation)]
        );
        // Only the outer surfaces of several layers of one kind have a name.
        assert_eq!(
            whole(&[Base, Base, SubBallast, SubBallast], zone),
            [Some(UnderBase), None, Some(Subgrade), None, Some(Formation)]
        );
        // The ballast in the calculation: the formation is under it, and its own top has no name.
        assert_eq!(
            whole(&[SubBallast, Ballast], zone),
            [Some(Subgrade), Some(Formation), None]
        );
        assert_eq!(whole(&[Base], zone), [Some(UnderBase), Some(Formation)]);
        assert_eq!(whole(&[], zone), [Some(Formation)]);
    }

    #[test]
    fn a_structure_is_no_surface_of_the_ground() {
        let structure = Some(UnderLayers::Structure);
        assert_eq!(surfaces(&[], structure), [None]);
        assert_eq!(surfaces(&[Some(SubBallast)], structure), [None, Some(Formation)]);
        assert_eq!(
            surfaces(&[Some(Base)], structure),
            [Some(UnderBase), Some(Formation)]
        );
    }

    #[test]
    fn what_the_kinds_do_not_say_has_no_name() {
        assert_eq!(surfaces(&[None], None), [None, None]);
        assert_eq!(
            surfaces(&[None, Some(SubBallast)], None),
            [None, None, Some(Formation)]
        );
        // The sub-ballast layer cannot lie under the base layer.
        assert_eq!(
            surfaces(&[Some(SubBallast), Some(Base)], None),
            [None, None, None]
        );
        let value = serde_json::json!({"layers_from_bottom": [{"kind": "sub_ballast"}, {"kind": "base"}]});
        assert!(!ShownSurfaces::of(&value, Language::English).in_order);
    }
}
