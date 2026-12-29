//! Textes affichés, dans la langue choisie (`lang` dans config.json) : ceux de `lang/`, les mêmes que pour l'iPad.
//! `tr("studio.close")` donne « Fermer » ; `tr_with("studio.sounds.rename", &[("name", &name)])` remplace aussi `{name}`.

use serde_json::Value;
use std::{cell::Cell, fmt::Display, sync::OnceLock};

/// Langues proposées, celle par défaut en premier.
pub const LANGS: &[(&str, &str)] = &[("fr", include_str!("../../lang/fr.json")), ("en", include_str!("../../lang/en.json"))];

// propre à chaque fil : les tests tournent côte à côte, chacun dans sa langue. Un autre fil reçoit donc ses textes déjà traduits.
thread_local! { static NOW: Cell<usize> = const { Cell::new(0) } }

fn texts(lang: usize) -> &'static Value {
    static ALL: OnceLock<Vec<Value>> = OnceLock::new();
    &ALL.get_or_init(|| LANGS.iter().map(|(_, t)| serde_json::from_str(t).unwrap_or_default()).collect())[lang]
}

/// Place dans `LANGS` ; langue absente ou inconnue : le français.
pub fn index(code: &str) -> usize { LANGS.iter().position(|(c, _)| *c == code).unwrap_or(0) }
pub fn choose(code: &str) { NOW.set(index(code)) }
/// Nom d'une langue, écrit dans cette langue.
pub fn name(lang: usize) -> &'static str { texts(lang)["lang.name"].as_str().unwrap_or(LANGS[lang].0) }

/// Le texte de ce nom. Un nom inconnu est rendu tel quel, comme les marques (« YouTube ») dans les listes de `model.rs`.
pub fn tr(key: &'static str) -> &'static str { texts(NOW.get())[key].as_str().unwrap_or(key) }
pub fn tr_with(key: &'static str, values: &[(&str, &dyn Display)]) -> String { values.iter().fold(tr(key).to_string(), |t, (k, v)| t.replace(&format!("{{{k}}}"), &v.to_string())) }
/// Une liste : jours, mois.
pub fn list(key: &str) -> Vec<&'static str> { texts(NOW.get())[key].as_array().into_iter().flatten().filter_map(|t| t.as_str()).collect() }

pub fn percent(v: impl Display) -> String { tr_with("unit.percent", &[("value", &v)]) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_follow_the_language() {
        assert_eq!((tr("studio.close"), tr("YouTube"), tr("")), ("Fermer", "YouTube", ""));
        assert_eq!((tr_with("studio.sounds.rename", &[("name", &"Bravo")]), percent(5)), ("Renommer Bravo".into(), "5 %".into()));
        choose("en"); assert_eq!((tr("studio.close"), percent(5), list("date.months")[7]), ("Close", "5%".into(), "August"));
        choose("inconnue"); assert_eq!((tr("studio.close"), list("date.days").len()), ("Fermer", 7));
        assert_eq!((0..LANGS.len()).map(name).collect::<Vec<_>>(), ["Français", "English"]);
    }
}
