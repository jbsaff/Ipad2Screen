//! Les autres sections : boutons, jeux, bruitages, thème, services, système.

use crate::{app::{IMAGES, Section, Studio, describe}, lang::{self, LANGS, percent, tr, tr_with}, look::{self, AMBER, CYAN, FIELD, GREEN, LINE, MUTED, RED, TEXT, VIOLET, bold, font, plain, primary, section, small}, model::{self, ACTIONS, Action, IDEAS, PRESETS, s}, preview};
use eframe::egui::{self, Align2, Color32, Frame, Margin, Rect, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, pos2, vec2};
use serde_json::{Value, json};
use std::{fs, path::Path, time::{Duration, Instant}};

fn strings(v: &Value) -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect() }
/// Comme `art.plain()` côté Python : le nom d'un jeu sans espaces ni accents particuliers.
fn same(a: &str, b: &str) -> bool { let p = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).flat_map(|c| c.to_lowercase()).collect::<String>(); p(a) == p(b) }
fn file_name(p: &str) -> String { Path::new(p).file_stem().map_or(String::new(), |n| n.to_string_lossy().into_owned()) }

/// Formats que le dashboard sait jouer.
const SOUNDS: &[&str] = if model::WIN { &["mp3", "wav"] } else { &["mp3", "wav", "ogg", "opus", "flac"] };

impl Studio {
    pub fn panel(&mut self, ui: &mut Ui) {
        match self.section { Section::Buttons => self.buttons_section(ui), Section::Games => self.games_section(ui), Section::Sounds => self.sounds_section(ui), Section::Theme => self.theme_section(ui), Section::Services => self.services_section(ui), Section::System => self.system_section(ui), Section::Layout => {} }
    }

    // ---- Boutons ----

    fn buttons_section(&mut self, ui: &mut Ui) {
        look::title(ui, tr("studio.menu.buttons"), tr("studio.buttons.about"));
        if !model::WIN { look::switch(ui, &mut self.store.now.config, "second_screen", true, tr("studio.buttons.add_second_screen")); }
        // les boutons « media » appartiennent à la carte Musique : on les garde sans les montrer
        let all = self.store.now.buttons.as_array().cloned().unwrap_or_default();
        let (media, mut deck): (Vec<_>, Vec<_>) = all.iter().cloned().partition(|b| b["kind"] == "media");
        let mut open = self.button; self.buttons(ui, &mut deck, &mut open, false); self.button = open;
        deck.extend(media); if deck != all && deck.len() + 1 >= all.len() { let same = deck.len() == all.len() && deck.iter().all(|b| all.contains(b)) && deck.iter().filter(|b| b["kind"] != "media").eq(all.iter().filter(|b| b["kind"] != "media")); if !same { self.store.now.buttons = deck.into() } }
    }

    /// Liste de boutons et réglage de celui qui est ouvert. `narrow` : dans le panneau de droite d'une carte Raccourcis.
    pub fn buttons(&mut self, ui: &mut Ui, l: &mut Vec<Value>, open: &mut usize, narrow: bool) {
        *open = (*open).min(l.len().saturating_sub(1));
        ui.horizontal_wrapped(|ui| {
            let size = if narrow { vec2(82.0, 70.0) } else { vec2(112.0, 92.0) };
            for (i, b) in l.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(size, Sense::click()); let on = i == *open;
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, s(b, "label")));
                ui.painter().rect(r, 14.0, if on { VIOLET.gamma_multiply(0.25) } else { look::CARD }, Stroke::new(if on { 2.0 } else { 1.0 }, if on { VIOLET } else if resp.hovered() { CYAN } else { LINE }), StrokeKind::Inside);
                self.face(ui, b, r);
                if resp.on_hover_text(model::steps(&b["cmd"]).iter().map(describe).collect::<Vec<_>>().join("\n")).clicked() { *open = i }
            }
            let (r, resp) = ui.allocate_exact_size(size, Sense::hover()); let _ = resp;
            ui.new_child(egui::UiBuilder::new().max_rect(r)).scope(|ui| ui.centered_and_justified(|ui| ui.menu_button(RichText::new("+").font(bold(26.0)).color(CYAN), |ui| {
                ui.set_min_width(220.0);
                let mut new = None;
                if ui.button(tr("studio.buttons.new_app")).clicked() { new = Some((tr("button.app"), "rocket", json!("@app "))); self.pick(if narrow { "step-l-0" } else { "step-d-0" }, false) }
                if ui.button(tr("studio.buttons.new_empty")).clicked() { new = Some((tr("button.new"), "star", json!("@open https://"))) }
                ui.separator();
                for (n, i, c) in IDEAS { if ui.button(tr(n)).clicked() { new = Some((tr(n), i, json!(c))) } }
                if let Some((n, i, c)) = new {
                    let used = self.store.now.clone(); let taken = |id: &str| used.buttons.as_array().into_iter().flatten().chain(used.layout["cards"].as_array().into_iter().flatten().flat_map(|c| c["buttons"].as_array().into_iter().flatten())).chain(l.iter()).any(|b| b["id"] == id);
                    l.push(json!({"id": model::free_id(&format!("b-{n}"), taken), "label": n, "kind": "cmd", "icon": i, "cmd": c})); *open = l.len() - 1; ui.close();
                }
            })));
        });
        if l.len() > 9 && !narrow { small(ui, tr("studio.buttons.too_many")); }
        if l.is_empty() { return }
        ui.add_space(6.0);
        let mut b = l[*open].clone(); let who = if narrow { "l" } else { "d" }; let mut gone = false;
        let mut edit = |ui: &mut Ui, me: &mut Studio| {
            ui.horizontal(|ui| {
                if ui.add_enabled_ui(*open > 0, |ui| me.art.button(ui, "left", tr("studio.move_left"), TEXT)).inner.clicked() { l.swap(*open, *open - 1); *open -= 1 }
                if ui.add_enabled_ui(*open + 1 < l.len(), |ui| me.art.button(ui, "right", tr("studio.move_right"), TEXT)).inner.clicked() { l.swap(*open, *open + 1); *open += 1 }
                if me.eng.on && me.art.button(ui, "play", tr("studio.buttons.try_it"), GREEN).clicked() { if me.store.pending() { me.store.save(); me.eng.press("reload") } me.eng.press(s(&b, "id")) }
                if me.art.button(ui, "trash", tr("studio.buttons.delete"), RED).clicked() { gone = true }
            });
            look::label(ui, tr("studio.buttons.name")); look::text(ui, &mut b, "label", tr("studio.buttons.name_hint"));
            look::label(ui, tr("studio.buttons.picture"));
            ui.horizontal_wrapped(|ui| {
                let app = b["kind"] == "app";
                if plain(ui, if app { tr("studio.buttons.change_logo") } else { tr("studio.buttons.app_logo") }).clicked() { me.pick(&format!("logo-{who}"), false) }
                if plain(ui, tr("studio.buttons.icon")).clicked() { me.pick(&format!("icon-{who}"), true) }
            });
            if let Some(a) = me.take(&format!("logo-{who}")) { b["kind"] = "app".into(); b["icon"] = a.into() }
            if let Some(a) = me.take(&format!("icon-{who}")) { b["kind"] = "cmd".into(); b["icon"] = a.into() }
            if b["kind"] != "app" { look::color(ui, &mut b, "color", "#35d6bf", tr("studio.buttons.icon_color")) }
            look::label(ui, tr("studio.buttons.action")); let mut steps = model::steps(&b["cmd"]); let old = steps.clone(); let mut cut = None; let many = steps.len();
            for (i, a) in steps.iter_mut().enumerate() {
                Frame::new().fill(if narrow { FIELD } else { look::BG }).stroke(Stroke::new(1.0, LINE)).corner_radius(12).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let mut k = a.index();
                        egui::ComboBox::from_id_salt(("action", who, i)).width(ui.available_width() - if many > 1 { 48.0 } else { 8.0 }).selected_text(tr(ACTIONS[k].0)).show_ui(ui, |ui| for (n, (t, win)) in ACTIONS.iter().enumerate() { if model::WIN || !win { ui.selectable_value(&mut k, n, tr(t)); } });
                        if k != a.index() { *a = Action::start(k) }
                        if many > 1 && me.art.button(ui, "trash", tr("studio.buttons.remove_action"), RED).clicked() { cut = Some(i) }
                    });
                    me.action(ui, a, &format!("step-{who}-{i}"), &mut b);
                });
            }
            if let Some(i) = cut { steps.remove(i); }
            if ui.add(egui::Button::new(RichText::new(tr("studio.buttons.add_action")).color(CYAN)).fill(Color32::TRANSPARENT).stroke(Stroke::NONE)).clicked() { steps.push(Action::App(String::new())) }
            if steps != old { b["cmd"] = model::command(&steps) }
            let pages: Vec<(String, String)> = me.store.now.layout["pages"].as_array().into_iter().flatten().map(|p| (s(p, "id").into(), s(p, "name").into())).collect();
            if !narrow && pages.len() > 1 {
                look::label(ui, tr("studio.buttons.pages")); let ids = strings(&b["pages"]); let mut every = ids.is_empty();
                if look::toggle(ui, &mut every, tr("studio.buttons.on_every_page")).changed() { if every { model::remove(&mut b, "pages") } else { b["pages"] = json!([pages[me.page.min(pages.len() - 1)].0]) } }
                if !every { for (id, name) in &pages { let mut on = ids.contains(id); if look::toggle(ui, &mut on, name).changed() { let l = model::list(&mut b, "pages"); if on { l.push(id.as_str().into()) } else if l.len() > 1 { l.retain(|x| x != id.as_str()) } } } }
            }
        };
        if narrow { edit(ui, self) } else { section(ui, tr("studio.buttons.this_button"), |ui| edit(ui, self)) }
        if gone { l.remove(*open); *open = open.saturating_sub(1) } else { l[*open] = b }
    }

    /// Champs propres à une action.
    fn action(&mut self, ui: &mut Ui, a: &mut Action, key: &str, b: &mut Value) {
        let field = |ui: &mut Ui, t: &mut String, hint: &str| ui.add(TextEdit::singleline(t).hint_text(hint).desired_width(f32::INFINITY).margin(Margin::symmetric(10, 7)));
        let got = self.take(key);
        match a {
            Action::App(n) => {
                if let Some(g) = got { if n.is_empty() && [tr("button.app"), tr("button.new"), ""].contains(&s(b, "label")) { b["label"] = g.as_str().into(); b["kind"] = "app".into(); b["icon"] = g.as_str().into() } *n = g }
                ui.horizontal(|ui| { if plain(ui, if n.is_empty() { tr("studio.action.choose_app") } else { n.as_str() }).clicked() { self.pick(key, false) } });
            }
            Action::Open(t) => { if let Some(g) = got { *t = g } field(ui, t, tr("studio.action.link_hint")); ui.horizontal(|ui| { if plain(ui, tr("studio.action.pick_file")).clicked() { self.browse(key, "", &["*"]) } if plain(ui, tr("studio.action.pick_folder")).clicked() { self.browse(key, "", &[]) } }); }
            Action::Page(p) => { let mut o: Vec<(String, String)> = vec![("next".into(), tr("studio.action.page_next").into()), ("prev".into(), tr("studio.action.page_previous").into())]; for (i, q) in self.store.now.layout["pages"].as_array().into_iter().flatten().enumerate() { o.push(((i + 1).to_string(), s(q, "name").into())) } let o: Vec<(String, &str)> = o.iter().map(|(a, b)| (a.clone(), b.as_str())).collect(); look::choices(ui, p, &o); }
            Action::Media(m) => { look::choices(ui, m, &[("play".into(), tr("studio.action.media_play")), ("prev".into(), tr("studio.action.media_previous")), ("next".into(), tr("studio.action.media_next"))]); }
            Action::Volume(app, step) => {
                look::choices(ui, step, &[("mute".into(), tr("studio.action.volume_mute")), ("+5".into(), "+5"), ("-5".into(), "−5"), ("+10".into(), "+10"), ("-10".into(), "−10")]);
                field(ui, app, &tr_with("studio.action.volume_app_hint", &[("example", &if model::WIN { "Discord.exe" } else { "Discord" })]));
            }
            Action::Keys(k) => { field(ui, k, "ctrl+shift+m"); small(ui, tr("studio.action.keys_hint")); }
            Action::Sound(id) => {
                let l = self.eng.data.get("sounds").map(|d| d["list"].clone()).unwrap_or(Value::Null); let name = l.as_array().and_then(|l| l.iter().find(|x| x["id"] == id.as_str())).map_or(id.clone(), |x| s(x, "label").into());
                egui::ComboBox::from_id_salt((key, "son")).width(200.0).selected_text(name).show_ui(ui, |ui| for x in l.as_array().into_iter().flatten().filter(|x| x["gone"] != true) { ui.selectable_value(id, s(x, "id").to_string(), s(x, "label")); });
            }
            Action::Discord(d) => { look::choices(ui, d, &[("mute".into(), tr("studio.action.discord_mic")), ("deaf".into(), tr("studio.action.discord_headphones"))]); }
            Action::Shell(c) => { field(ui, c, tr("studio.action.command_hint")); small(ui, tr("studio.action.command_about")); }
            Action::Mic => { small(ui, tr("studio.action.mic_about")); }
            Action::Capture | Action::Captures | Action::Lock => {}
        }
    }

    fn face(&mut self, ui: &Ui, b: &Value, r: Rect) {
        let logo = if b["kind"] == "app" { self.art.apps.get(s(b, "icon")).cloned().or_else(|| self.eng.data.get("buttons").and_then(|l| l.as_array()?.iter().find(|m| m["id"] == b["id"]).map(|m| s(m, "icon").to_string()))) } else { None };
        let c = r.center() - vec2(0.0, 10.0);
        if let Some(t) = logo.and_then(|u| self.art.picture(ui.ctx(), &u)) { ui.painter().image(t.id(), Rect::from_center_size(c, vec2(34.0, 34.0)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE); }
        else { self.art.icon(ui, if b["kind"] == "app" { "rocket" } else { s(b, "icon") }, c, 28.0, model::hex(s(b, "color")).map_or(CYAN, look::rgb)) }
        look::line(ui.painter(), pos2(r.center().x, r.bottom() - 16.0), Align2::CENTER_CENTER, s(b, "label"), font(12.5), TEXT, r.width() - 12.0);
    }

    // ---- Jeux ----

    fn games_section(&mut self, ui: &mut Ui) {
        look::title(ui, tr("studio.menu.games"), tr("studio.games.about"));
        let games = self.eng.data.get("games").and_then(|g| g.as_array()).cloned().unwrap_or_default();
        section(ui, tr("studio.games.shown"), |ui| {
            if games.is_empty() { small(ui, if self.eng.on { tr("studio.games.none") } else { tr("studio.games.start_to_see") }); return }
            small(ui, tr("studio.games.order_hint"));
            let names: Vec<String> = games.iter().map(|g| s(g, "label").into()).collect(); let mut order = None;
            ui.horizontal_wrapped(|ui| for (i, g) in games.iter().enumerate() {
                let (r, _) = ui.allocate_exact_size(vec2(118.0, 232.0), Sense::hover()); let poster = Rect::from_min_size(r.min, vec2(118.0, 172.0));
                preview::game_cover(ui, ui.painter(), &mut self.art, g, poster, 12.0, FIELD);
                look::line(ui.painter(), pos2(r.center().x, poster.bottom() + 11.0), Align2::CENTER_CENTER, &names[i], bold(12.5), TEXT, 114.0);
                // `new_child` : dessiné par-dessus la tuile, sans déplacer la suivante
                let mut bar = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(r.left(), poster.bottom() + 24.0), r.max)).id_salt(&names[i]));
                bar.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if ui.add_enabled_ui(i > 0, |ui| self.art.button(ui, "left", tr("studio.games.move_earlier"), TEXT)).inner.clicked() { let mut n = names.clone(); n.swap(i, i - 1); order = Some(n) }
                    if self.art.button(ui, "image", tr("studio.games.change_pictures"), CYAN).clicked() { self.drafts.insert("game".into(), s(g, "id").into()); self.drafts.insert("game-name".into(), names[i].clone()); }
                    if self.art.button(ui, "eyeoff", tr("studio.games.hide"), RED).clicked() { let mut l = strings(&self.store.now.config["games_hidden"]); l.push(names[i].clone()); self.store.now.config["games_hidden"] = json!(l) }
                });
            });
            if let Some(n) = order { self.store.now.config["games_first"] = json!(n) }
            if !strings(&self.store.now.config["games_first"]).is_empty() && plain(ui, tr("studio.games.automatic_order")).clicked() { self.store.now.config["games_first"] = json!([]) }
        });
        if let Some(id) = self.drafts.get("game").cloned() {
            let name = self.drafts.get("game-name").cloned().unwrap_or_default(); let slug = id.trim_start_matches("game-").trim_start_matches("steam-").to_string(); let mut close = false;
            section(ui, &tr_with("studio.games.pictures_of", &[("name", &name)]), |ui| {
                for (kind, t, about) in [("affiche", tr("studio.games.cover"), tr("studio.games.cover_about")), ("fond", tr("studio.games.background"), tr("studio.games.background_about")), ("logo", tr("studio.games.logo"), tr("studio.games.logo_about"))] {
                    ui.horizontal(|ui| { let k = format!("img-{kind}"); if plain(ui, &format!("{t}…")).clicked() { self.browse(&k, tr("studio.picture_files"), IMAGES) } small(ui, about); if let Some(p) = self.take(&k) { match self.keep_image(&slug, kind, Path::new(&p)) { Ok(()) => self.say(tr_with("studio.games.picture_changed", &[("picture", &t)])), Err(e) => self.fail(e) } } });
                }
                ui.horizontal(|ui| { if plain(ui, tr("studio.games.restore_pictures")).clicked() { self.forget_images(&slug); self.say(tr("studio.games.pictures_restored")) } if plain(ui, tr("studio.close")).clicked() { close = true } });
            });
            if close { self.drafts.remove("game"); }
        }
        section(ui, tr("studio.games.add"), |ui| {
            small(ui, tr("studio.games.add_about"));
            let mut l = self.store.now.config["games"].as_array().cloned().unwrap_or_default(); let old = l.clone(); let mut gone = None;
            for (i, g) in l.iter_mut().enumerate() {
                Frame::new().fill(look::BG).stroke(Stroke::new(1.0, LINE)).corner_radius(12).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.horizontal(|ui| { ui.scope(|ui| { ui.set_max_width(ui.available_width() - 44.0); look::text(ui, g, "name", tr("studio.games.name_hint")); }); if self.art.button(ui, "trash", tr("studio.delete"), RED).clicked() { gone = Some(i) } });
                    look::text(ui, g, "cmd", tr("studio.games.command_hint"));
                    ui.collapsing(tr("studio.games.recognize"), |ui| { look::text(ui, g, "exe", tr("studio.games.program_hint")); small(ui, tr("studio.games.program_about")); });
                });
            }
            if let Some(i) = gone { l.remove(i); }
            let mut add = |name: String, cmd: String, icon: String, exe: String| { let name = if l.iter().any(|g| same(s(g, "name"), &name)) { format!("{name} 2") } else { name }; let mut g = json!({"name": name, "cmd": cmd}); if !icon.is_empty() { g["icon"] = icon.into() } if !exe.is_empty() { g["exe"] = exe.into() } l.push(g) };
            if let Some(a) = self.take("game-app") { add(a.clone(), format!("@app {a}"), a, "".into()) }
            if let Some(p) = self.take("game-file") { let exe = Path::new(&p).file_name().map_or("".into(), |n| n.to_string_lossy().into_owned()); if model::WIN { add(file_name(&p), format!("@open {p}"), p, exe) } else { add(file_name(&p), format!("'{}'", p.replace('\'', "'\\''")), "".into(), exe) } }
            ui.horizontal_wrapped(|ui| {
                if primary(ui, tr("studio.games.add_app")).clicked() { self.pick("game-app", false) }
                if plain(ui, tr("studio.games.add_program")).clicked() { self.browse("game-file", "", &["*"]) }
                if plain(ui, tr("studio.games.add_address")).clicked() { add(tr("studio.games.new_game").into(), "@open https://".into(), "".into(), "".into()) }
            });
            if l != old { self.store.now.config["games"] = l.into() }
        });
        section(ui, tr("studio.games.folders"), |ui| {
            small(ui, tr("studio.games.folders_about"));
            let mut l = strings(&self.store.now.config["games_folders"]); let n = l.len(); let mut gone = None;
            for (i, f) in l.iter().enumerate() { ui.horizontal(|ui| { if self.art.button(ui, "trash", tr("studio.games.forget_folder"), RED).clicked() { gone = Some(i) } ui.label(f); }); }
            if let Some(i) = gone { l.remove(i); }
            if let Some(p) = self.take("game-folder") { if !l.contains(&p) { l.push(p) } }
            if plain(ui, tr("studio.games.add_folder")).clicked() { self.browse("game-folder", "", &[]) }
            if l.len() != n || gone.is_some() { self.store.now.config["games_folders"] = json!(l) }
            let c = &mut self.store.now.config; look::switch(ui, c, "online_images", true, tr("studio.games.search_steam_pictures"));
        });
        let mut hidden = strings(&self.store.now.config["games_hidden"]);
        if !hidden.is_empty() { section(ui, tr("studio.games.hidden"), |ui| ui.horizontal_wrapped(|ui| { let n = hidden.len(); hidden.retain(|h| !plain(ui, &tr_with("studio.put_back", &[("name", h)])).clicked()); if hidden.len() != n { self.store.now.config["games_hidden"] = json!(hidden) } }).inner) }
    }

    fn forget_images(&mut self, slug: &str) {
        for kind in ["affiche", "fond", "logo"] { self.drop_image(slug, kind) }
        self.store.now.config["images_changed"] = preview::local().into();
    }
    fn drop_image(&self, slug: &str, kind: &str) {
        let name = format!("{slug}-{kind}.");
        for f in fs::read_dir(self.store.dir.join("images")).into_iter().flatten().flatten() { if f.file_name().to_string_lossy().starts_with(&name) { let _ = fs::remove_file(f.path()); } }
    }
    /// Copie une image choisie par l'utilisateur dans ses réglages, à la place de l'ancienne.
    pub fn keep_image(&mut self, slug: &str, kind: &str, from: &Path) -> Result<(), String> {
        let ext = from.extension().map_or("".into(), |e| e.to_string_lossy().to_lowercase());
        if !IMAGES.contains(&ext.as_str()) { return Err(tr("studio.not_a_picture").into()) }
        let data = fs::read(from).map_err(|e| e.to_string())?; let dir = self.store.dir.join("images"); fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        self.drop_image(slug, kind);
        fs::write(dir.join(format!("{slug}-{kind}.{ext}")), data).map_err(|e| e.to_string())?;
        self.store.now.config["images_changed"] = preview::local().into();          // le dashboard relit ses jeux
        Ok(())
    }

    // ---- Bruitages ----

    fn sounds_section(&mut self, ui: &mut Ui) {
        look::title(ui, tr("studio.menu.sounds"), tr("studio.sounds.about"));
        let (d, dir) = (self.eng.data.get("sounds").cloned().unwrap_or(Value::Null), self.store.dir.join("sons"));
        let c = &self.store.now.config; let mut names = if c["sounds_names"].is_object() { c["sounds_names"].clone() } else { json!({}) };
        let [mut order, mut hidden, mut gone] = ["sounds_order", "sounds_hidden", "sounds_deleted"].map(|k| strings(&c[k])); let before = (order.clone(), hidden.clone(), gone.clone(), names.clone());
        let mut list = d["list"].as_array().cloned().unwrap_or_default(); list.sort_by_key(|x| order.iter().position(|o| o == s(x, "id")).unwrap_or(usize::MAX));
        let (out, shown): (Vec<Value>, Vec<Value>) = list.into_iter().partition(|x| gone.iter().any(|g| g == s(x, "id")));
        let origin = |x: &Value| s(x, if x["name"].is_string() { "name" } else { "label" }).to_string();
        let called = |x: &Value, n: &Value| n[s(x, "id")].as_str().map_or_else(|| origin(x), str::to_string);
        if let Some(p) = self.take("sound") {
            let to = dir.join(Path::new(&p).file_name().unwrap_or_default()); let id = format!("s-f-{}", sound_id(&to.file_name().unwrap_or_default().to_string_lossy())); let back = gone.contains(&id);
            match fs::create_dir_all(&dir).and_then(|_| if to.exists() && !back { Err(std::io::Error::other(tr("studio.sounds.name_taken"))) } else { fs::copy(&p, &to).map(|_| ()) }) { Ok(()) => { gone.retain(|g| *g != id); self.say(tr("studio.sounds.added")); self.eng.press("reload") } Err(e) => self.fail(e.to_string()) }
        }
        section(ui, "", |ui| {
            ui.horizontal_wrapped(|ui| {
                if primary(ui, tr("studio.sounds.add")).clicked() { self.browse("sound", tr("studio.sounds.sound_files"), SOUNDS) }
                if d["sync"] == true && plain(ui, tr("studio.sounds.fetch_from_discord")).on_hover_text(tr("studio.sounds.fetch_about")).clicked() { self.eng.press("sync-sounds"); self.say(tr("studio.sounds.fetching")) }
                if !order.is_empty() && plain(ui, tr("studio.sounds.original_order")).clicked() { order.clear() }
            });
            if shown.is_empty() { small(ui, if self.eng.on { tr("studio.sounds.none") } else { tr("studio.sounds.start_to_see") }); return }
            small(ui, tr("studio.sounds.list_hint"));
            small(ui, match s(&d, "to") { "all" => tr("studio.sounds.heard_by_channel"), "linked" => tr("studio.sounds.heard_on_this_pc"), _ => tr("studio.sounds.not_shared") });
            ui.add_space(4.0); let mut moved = None; let gap = 8.0; let cols = ((ui.available_width() + gap) / 300.0).floor().max(1.0); let w = (ui.available_width() + gap) / cols - gap;
            for line in shown.chunks(cols as usize) { ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = gap; for x in line {
                let (id, name) = (s(x, "id"), called(x, &names)); let off = hidden.iter().any(|h| h == id);
                let (r, _) = ui.allocate_exact_size(vec2(w, 44.0), Sense::hover()); let body = Rect::from_min_max(r.min, pos2(r.right() - 114.0, r.bottom()));
                let zone = ui.interact(r, ui.scope_id().with(("cible", id)), Sense::hover());
                let over = zone.dnd_hover_payload::<String>().is_some_and(|p| *p != id);
                if let Some(p) = zone.dnd_release_payload::<String>() { moved = Some((p.to_string(), id.to_string())) }
                ui.painter().rect(r, 11.0, FIELD, Stroke::new(if over { 2.0 } else { 1.0 }, if over { VIOLET } else { LINE }), StrokeKind::Inside);
                if self.drafts.get("sound-id").is_some_and(|d| d == id) {
                    let edit = TextEdit::singleline(self.drafts.entry("sound-name".into()).or_default()).id(egui::Id::unique("sound-name")).hint_text(origin(x)).char_limit(40).margin(Margin::symmetric(8, 5));
                    let e = ui.put(Rect::from_min_max(pos2(r.left() + 6.0, r.top() + 7.0), pos2(body.right() - 2.0, r.bottom() - 7.0)), edit);
                    if e.lost_focus() {      // Entrée ou clic ailleurs : garder ; Échap : annuler ; vide : nom d'origine
                        self.drafts.remove("sound-id"); let t = self.drafts.remove("sound-name").unwrap_or_default(); let t = t.trim();
                        if !ui.input(|i| i.key_pressed(egui::Key::Escape)) { if t.is_empty() || t == origin(x) { model::remove(&mut names, id) } else { names[id] = t.into() } }
                    }
                } else {
                    let b = ui.interact(body, ui.scope_id().with(("son", id)), Sense::click_and_drag()); b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr_with("studio.sounds.listen", &[("name", &name)])));
                    let color = if off { MUTED.gamma_multiply(0.6) } else { TEXT };
                    self.art.icon(ui, if off { "eyeoff" } else { "music" }, pos2(r.left() + 22.0, r.center().y), 17.0, if off { color } else { VIOLET }); look::line(ui.painter(), pos2(r.left() + 40.0, r.center().y), Align2::LEFT_CENTER, &name, bold(13.5), color, body.width() - 44.0);
                    if b.clicked() { self.eng.press(id) }
                    if b.dragged() && let Some(p) = ui.ctx().pointer_latest_pos() { ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, b.id)).text(p + vec2(14.0, 0.0), Align2::LEFT_CENTER, &name, bold(14.0), VIOLET); }
                    b.dnd_set_drag_payload(id.to_string()); b.on_hover_cursor(egui::CursorIcon::Grab);
                }
                let mut bar = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(body.right(), r.top() + 2.0), r.max)).id_salt(id));
                bar.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if self.art.button(ui, "pencil", &tr_with("studio.sounds.rename", &[("name", &name)]), MUTED).clicked() { self.drafts.insert("sound-id".into(), id.into()); self.drafts.insert("sound-name".into(), name.clone()); ui.memory_mut(|m| m.request_focus(egui::Id::unique("sound-name"))) }
                    if off { if self.art.button(ui, "eye", &tr_with("studio.sounds.show", &[("name", &name)]), GREEN).clicked() { hidden.retain(|h| h != id) } } else if self.art.button(ui, "eyeoff", &tr_with("studio.sounds.hide", &[("name", &name)]), MUTED).clicked() { hidden.push(id.into()) }
                    if self.art.button(ui, "trash", &tr_with("studio.sounds.delete", &[("name", &name)]), RED).clicked() { gone.push(id.into()) }
                });
            } }); }
            if let Some((from, to)) = moved {
                let mut ids: Vec<String> = shown.iter().map(|x| s(x, "id").into()).collect(); let at = |v: &[String], i: &str| v.iter().position(|x| x == i);
                if let (Some(a), Some(b)) = (at(&ids, &from), at(&ids, &to)) && a != b { let x = ids.remove(a); ids.insert(b, x); order = ids }
            }
            small(ui, tr("studio.sounds.button_hint"));
        });
        if !out.is_empty() { egui::CollapsingHeader::new(tr_with("studio.sounds.deleted", &[("count", &out.len())])).id_salt("sons-supprimes").show(ui, |ui| ui.horizontal_wrapped(|ui| for x in &out {
            let (id, name) = (s(x, "id"), called(x, &names));
            if plain(ui, &tr_with("studio.put_back", &[("name", &name)])).clicked() { gone.retain(|g| g != id) }
            // tes propres fichiers : seuls à pouvoir être effacés pour de bon
            if let Some(f) = id.strip_prefix("s-f-") && self.confirm(ui, id, tr("studio.sounds.erase_file")) {
                let mut done = true;
                for p in fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| sound_id(&n.to_string_lossy()) == f)) { if let Err(e) = fs::remove_file(&p) { done = false; self.fail(e.to_string()) } }
                if done { gone.retain(|g| g != id); self.eng.press("reload") }
            }
        })); }
        let c = &mut self.store.now.config;
        for (key, new, old) in [("sounds_order", order, before.0), ("sounds_hidden", hidden, before.1), ("sounds_deleted", gone, before.2)] { if new != old { c[key] = json!(new) } }
        if names != before.3 { c["sounds_names"] = names }
    }

    // ---- Thème ----

    fn theme_section(&mut self, ui: &mut Ui) {
        look::title(ui, tr("studio.menu.theme"), "");
        let full = ui.available_width(); let show = Rect::from_min_size(ui.cursor().min, vec2(full, (full * 0.5).min(380.0)));
        ui.allocate_rect(show, Sense::hover());
        let (mut sel, page) = (None, self.page); preview::show(ui, show, &mut self.art, &self.eng.data, &self.store.now, page, &sel.take(), &mut None, false);
        ui.add_space(8.0);
        let mut t = self.store.now.layout["theme"].clone(); if !t.is_object() { t = json!({}) } let old = t.clone();
        section(ui, tr("studio.theme.presets"), |ui| ui.horizontal_wrapped(|ui| for p in PRESETS {
            let (r, resp) = ui.allocate_exact_size(vec2(118.0, 82.0), Sense::click()); resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr(p.name)));
            let on = s(&t, "accent") == p.accent && s(&t, "bg") == p.bg; let q = ui.painter();
            q.rect(r, 14.0, look::hex(p.bg), Stroke::new(if on { 2.0 } else { 1.0 }, if on { CYAN } else if resp.hovered() { VIOLET } else { LINE }), StrokeKind::Inside);
            q.rect_filled(Rect::from_min_size(r.min + vec2(12.0, 12.0), vec2(58.0, 30.0)), 7.0, look::hex(p.card)); q.rect_filled(Rect::from_min_size(r.min + vec2(20.0, 24.0), vec2(28.0, 5.0)), 2.0, look::hex(p.text)); q.circle_filled(r.min + vec2(92.0, 27.0), 12.0, look::hex(p.accent));
            q.text(r.left_bottom() + vec2(12.0, -17.0), Align2::LEFT_CENTER, tr(p.name), bold(13.0), look::hex(p.text));
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { for (k, v) in [("bg", p.bg), ("card", p.card), ("text", p.text), ("accent", p.accent), ("fx", p.fx)] { t[k] = v.into() } }
        }));
        section(ui, tr("studio.theme.colors"), |ui| {
            ui.columns(2, |c| {
                for (k, d, n) in [("accent", "#35d6bf", tr("studio.theme.main_color")), ("bg", "#06080c", tr("studio.theme.background")), ("card", "#0e1219", tr("studio.theme.cards")), ("text", "#eef2f7", tr("studio.theme.text"))] { look::color(&mut c[0], &mut t, k, d, n) }
                for (k, d, n) in [("cyan", "#56d6e6", tr("studio.theme.cyan")), ("purple", "#a78bfa", tr("studio.theme.purple")), ("amber", "#f5c451", tr("studio.theme.yellow")), ("pink", "#ff8ab4", tr("studio.theme.pink")), ("green", "#7fd1ae", tr("studio.theme.green"))] { look::color(&mut c[1], &mut t, k, d, n) }
            });
            look::label(ui, tr("studio.theme.card_opacity")); look::number(ui, &mut t, "opacity", 20.0..=100.0, 100.0, &percent("")); look::label(ui, tr("studio.theme.corners")); look::number(ui, &mut t, "radius", 0.0..=36.0, 18.0, " px");
        });
        section(ui, tr("studio.theme.wallpaper"), |ui| {
            ui.horizontal(|ui| { if primary(ui, tr("studio.theme.choose_wallpaper")).clicked() { self.browse("wall", tr("studio.picture_files"), IMAGES) } if !s(&t, "wallpaper").is_empty() { if plain(ui, tr("studio.remove")).clicked() { model::remove(&mut t, "wallpaper") } small(ui, &file_name(s(&t, "wallpaper"))); } });
            if let Some(p) = self.take("wall") { t["wallpaper"] = p.into(); if t["opacity"].is_null() { t["opacity"] = 78.into() } }
            if !s(&t, "wallpaper").is_empty() { look::label(ui, tr("studio.theme.blur")); look::number(ui, &mut t, "blur", 0.0..=30.0, 0.0, ""); look::label(ui, tr("studio.theme.darken")); look::number(ui, &mut t, "dim", 0.0..=90.0, 30.0, &percent("")); }
            look::label(ui, tr("studio.theme.animation")); let mut fx = s(&t, "fx").to_string(); if look::choices(ui, &mut fx, &[("".into(), tr("studio.theme.no_animation")), ("rain".into(), tr("studio.theme.rain")), ("snow".into(), tr("studio.theme.snow")), ("stars".into(), tr("studio.theme.stars")), ("embers".into(), tr("studio.theme.embers"))]) { t["fx"] = fx.into() }
        });
        if t != old {
            let styled = ["bg", "card", "text", "accent", "opacity", "radius", "cyan", "purple", "amber", "pink", "green"].iter().any(|k| !t[*k].is_null());
            if styled { t["vars"] = model::theme_vars(&t) } else { model::remove(&mut t, "vars") }
            self.store.now.layout["theme"] = t;
        }
        let lay = &mut self.store.now.layout;
        section(ui, tr("studio.theme.clock_and_night"), |ui| {
            let mut c = lay["clock"].clone(); if !c.is_object() { c = json!({}) } let old = c.clone();
            look::switch(ui, &mut c, "seconds", true, tr("studio.theme.show_seconds")); look::switch(ui, &mut c, "h12", false, tr("studio.theme.twelve_hour_clock")); if c != old { lay["clock"] = c }
            let mut n = lay["night"].clone(); if !n.is_object() { n = json!({}) } let old = n.clone();
            if look::switch(ui, &mut n, "on", false, tr("studio.theme.dim_at_night")) && n["from"].is_null() { n["from"] = "23:00".into(); n["to"] = "07:00".into(); n["level"] = 60.into() }
            if n["on"] == true {
                ui.horizontal(|ui| for (k, t) in [("from", tr("studio.theme.night_from")), ("to", tr("studio.theme.night_to"))] { ui.label(t); let m: Vec<i32> = s(&n, k).split(':').filter_map(|x| x.parse().ok()).collect(); let (mut h, mut q) = if let [h, q] = m[..] { (h, q) } else { (0, 0) }; let a = ui.add(egui::DragValue::new(&mut h).range(0..=23).suffix(" h")).changed(); let b = ui.add(egui::DragValue::new(&mut q).range(0..=59)).changed(); if a || b { n[k] = format!("{h:02}:{q:02}").into() } });
                look::number(ui, &mut n, "level", 10.0..=95.0, 60.0, &tr_with("studio.theme.darker", &[("value", &"")])); small(ui, tr("studio.theme.touch_wakes"));
            }
            if n != old { lay["night"] = n }
        });
        if !self.store.now.layout["theme"].as_object().is_none_or(|o| o.is_empty()) && plain(ui, tr("studio.theme.restore")).clicked() { self.store.now.layout["theme"] = json!({}) }
    }

    // ---- Services ----

    /// Recherche d'une ville. Renvoie celle que l'on choisit.
    pub fn city(&mut self, ui: &mut Ui, id: &str) -> Option<Value> {
        let (k, job) = (format!("city-{id}"), format!("geo-{id}")); let mut t = self.drafts.remove(&k).unwrap_or_default(); let mut got = None;
        ui.horizontal(|ui| {
            let r = ui.add(TextEdit::singleline(&mut t).hint_text(tr("studio.city.hint")).desired_width(ui.available_width() - 110.0).margin(Margin::symmetric(10, 7)));
            if (plain(ui, tr("studio.search")).clicked() || r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) && !t.trim().is_empty() { self.eng.ask(&job, &["geocode", t.trim()], None) }
        });
        if let Some(l) = self.answers.get(&job) { if l.as_array().is_some_and(|l| l.is_empty()) { small(ui, tr("studio.city.not_found")); } for p in l.as_array().into_iter().flatten() { if ui.button(s(p, "name")).clicked() { got = Some(p.clone()) } } }
        if got.is_some() { self.answers.remove(&job); t.clear() }
        self.drafts.insert(k, t); got
    }

    /// Champ d'un mot de passe : on peut l'écrire ou le remplacer, jamais le relire.
    pub fn secret(&mut self, ui: &mut Ui, name: &str, hint: &str) {
        let state = self.answers.get("secrets").map(|v| v[name].clone()).unwrap_or(Value::Null);
        if state.is_null() && !self.answers.contains_key(&format!("asked-{name}")) { self.answers.insert(format!("asked-{name}"), true.into()); self.eng.ask("secrets", &["secret-state", name], None) }
        let k = format!("secret-{name}"); let mut t = self.drafts.remove(&k).unwrap_or_default();
        ui.horizontal(|ui| {
            let known = state == true;
            ui.add(TextEdit::singleline(&mut t).password(true).hint_text(if known { tr("studio.services.password_saved") } else { hint }).desired_width(ui.available_width() - 122.0).margin(Margin::symmetric(10, 7)));
            if t.is_empty() { ui.label(RichText::new(if known { tr("studio.saved") } else { tr("studio.empty") }).font(bold(12.5)).color(if known { GREEN } else { MUTED })); }
            else if primary(ui, tr("studio.save")).clicked() { self.eng.ask("secret-set", &["secret-set", name], Some(std::mem::take(&mut t))); self.answers.remove(&format!("asked-{name}")); }
        });
        if !t.is_empty() { self.drafts.insert(k, t); }
    }

    /// Service facultatif : un interrupteur, puis ses réglages. Éteint, ses réglages sont mis de côté dans `<clé>_off`.
    fn service(&mut self, ui: &mut Ui, key: &str, name: &str, about: &str, start: Value, add: impl FnOnce(&mut Self, &mut Ui, &mut Value)) {
        section(ui, name, |ui| {
            small(ui, about); let mut v = self.store.now.config[key].clone(); let old = v.clone(); let mut on = !v.is_null(); let off = format!("{key}_off"); let label = if on { tr("studio.services.enabled") } else { tr("studio.services.disabled") };
            if look::toggle(ui, &mut on, label).changed() {
                if on { let kept = self.store.now.config[&off].clone(); v = if kept.is_null() { start } else { kept }; model::remove(&mut self.store.now.config, &off) } else { self.store.now.config[&off] = v; v = Value::Null }
            }
            if on { add(self, ui, &mut v) }
            if v != old { self.store.now.config[key] = v }
        });
    }

    /// Linux : l'assistant de liaison, directement dans la fenêtre.
    fn discord_form(&mut self, ui: &mut Ui, linked: bool) {
        egui::CollapsingHeader::new(if linked { tr("studio.discord.link_again") } else { tr("studio.discord.link") }).default_open(!linked).show(ui, |ui| {
            for t in [tr("studio.discord.step_application"), tr("studio.discord.step_redirect"), tr("studio.discord.step_secret")] { small(ui, t); }
            if plain(ui, tr("studio.discord.open_portal")).clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab("https://discord.com/developers/applications")) }
            let (mut id, mut key) = (self.drafts.remove("discord-id").unwrap_or_default(), self.drafts.remove("discord-key").unwrap_or_default());
            let field = |ui: &mut Ui, t: &mut String, hint: &str, hide: bool| ui.add(TextEdit::singleline(t).password(hide).hint_text(hint).desired_width(f32::INFINITY).margin(Margin::symmetric(10, 7)));
            field(ui, &mut id, tr("studio.discord.client_id_hint"), false); field(ui, &mut key, tr("studio.discord.client_secret_hint"), true);
            if !id.trim().is_empty() && !key.trim().is_empty() && primary(ui, tr("studio.discord.submit")).clicked() { self.say(tr("studio.discord.checking")); self.eng.ask("discord-link", &["discord", id.trim()], Some(std::mem::take(&mut key))) }
            self.drafts.insert("discord-id".into(), id); self.drafts.insert("discord-key".into(), key);
        });
    }

    fn services_section(&mut self, ui: &mut Ui) {
        look::title(ui, tr("studio.menu.services"), tr("studio.services.about"));
        section(ui, tr("studio.city.heading"), |ui| {
            let c = &self.store.now.config; small(ui, &tr_with(if s(c, "city").is_empty() { "studio.city.position" } else { "studio.city.city_and_position" }, &[("city", &s(c, "city")), ("latitude", &c["latitude"]), ("longitude", &c["longitude"])]));
            if let Some(p) = self.city(ui, "home") { let c = &mut self.store.now.config; c["latitude"] = p["latitude"].clone(); c["longitude"] = p["longitude"].clone(); c["city"] = p["name"].clone() }
        });
        section(ui, "Discord", |ui| {
            let d = self.eng.data.get("discord").map(|d| d["rpc"]["status"].clone()).unwrap_or(Value::Null); let linked = self.store.now.config["discord_client_id"].is_string();
            small(ui, match d.as_str().unwrap_or("") { "ok" => tr("studio.discord.status_ok"), _ if linked => tr("studio.discord.status_linked"), _ => tr("studio.discord.status_not_linked") });
            if !model::WIN { return self.discord_form(ui, linked) }
            if plain(ui, if linked { tr("studio.discord.link_again_wizard") } else { tr("studio.discord.link_wizard") }).clicked() && !self.eng.wizard("--discord") { self.fail(tr("studio.assistant_failed")) }
        });
        section(ui, "Claude Code", |ui| {
            small(ui, tr("studio.claude.about"));
            if !self.answers.contains_key("claude") { self.answers.insert("claude".into(), Value::Null); self.eng.ask("claude", &["claude", "state"], None) }
            let mut on = self.answers["claude"]["on"] == true; if look::toggle(ui, &mut on, tr("studio.claude.show_usage")).changed() { self.eng.ask("claude", &["claude", if on { "on" } else { "off" }], None) }
            look::label(ui, tr("studio.claude.cube_hub_folder")); let mut c = self.store.now.config["cube_hub"].clone(); let old = c.clone();
            ui.horizontal(|ui| { if plain(ui, tr("studio.choose")).clicked() { self.browse("cube", "", &[]) } if c.is_string() { if plain(ui, tr("studio.remove")).clicked() { c = Value::Null } else { small(ui, c.as_str().unwrap_or("")); } } });
            if let Some(p) = self.take("cube") { c = p.into() } if c != old { self.store.now.config["cube_hub"] = c }
        });
        self.service(ui, "trams", tr("studio.trams.heading"), tr("studio.trams.about"), json!({"lines": ["T1"], "stop_ids": []}), |me, ui, v| {
            for (k, t, h) in [("lines", tr("studio.trams.lines"), "T1, T4"), ("stop_ids", tr("studio.trams.stop_numbers"), "12345, 67890")] {
                look::label(ui, t); let d = format!("list-{k}"); let now = v[k].as_array().into_iter().flatten().map(|x| x.as_str().map_or(x.to_string(), String::from)).collect::<Vec<_>>().join(", "); let mut text = me.drafts.get(&d).cloned().unwrap_or(now);
                let r = ui.add(TextEdit::singleline(&mut text).hint_text(h).desired_width(f32::INFINITY).margin(Margin::symmetric(10, 7)));
                if r.changed() { v[k] = text.split([',', ' ', ';']).filter(|x| !x.is_empty()).filter_map(|x| if k == "lines" { Some(json!(x)) } else { x.parse::<u64>().ok().map(Value::from) }).collect() }
                if r.has_focus() { me.drafts.insert(d, text); } else { me.drafts.remove(&d); }
            }
            look::label(ui, tr("studio.trams.user_name")); me.secret(ui, "grandlyon_user", tr("studio.trams.account_address")); look::label(ui, tr("studio.services.password_heading")); me.secret(ui, "grandlyon_password", tr("studio.services.password"));
        });
        self.service(ui, "notion", tr("studio.notion.heading"), tr("studio.notion.about"), json!({"database": "", "title": tr("studio.notion.default_title_column"), "date": tr("studio.notion.date_column"), "status": tr("studio.notion.status_column"), "done": tr("studio.notion.default_done_status"), "kind": tr("studio.notion.type_column"), "exam": tr("studio.notion.default_exam_type")}), |me, ui, v| {
            look::label(ui, tr("studio.notion.integration_key")); me.secret(ui, "notion_token", "ntn_…"); look::label(ui, tr("studio.notion.database_id")); look::text(ui, v, "database", tr("studio.notion.database_id_hint"));
            ui.collapsing(tr("studio.notion.column_names"), |ui| for (k, t) in [("title", tr("studio.notion.title_column")), ("date", tr("studio.notion.date_column")), ("status", tr("studio.notion.status_column")), ("done", tr("studio.notion.done_status")), ("kind", tr("studio.notion.type_column")), ("exam", tr("studio.notion.exam_type"))] { ui.horizontal(|ui| { ui.add_sized([130.0, 24.0], egui::Label::new(t)); look::text(ui, v, k, t); }); });
        });
        self.service(ui, "imap", tr("studio.imap.heading"), tr("studio.imap.about"), json!({"name": "Mail", "host": "", "port": 993, "folder": "INBOX", "secret": "imap"}), |me, ui, v| {
            for (k, t, h) in [("name", tr("studio.imap.display_name"), "Mail"), ("host", tr("studio.imap.server"), tr("studio.imap.server_hint")), ("folder", tr("studio.imap.folder"), "INBOX")] { ui.horizontal(|ui| { ui.add_sized([130.0, 24.0], egui::Label::new(t)); look::text(ui, v, k, h); }); }
            let k = if s(v, "secret").is_empty() { "imap".to_string() } else { s(v, "secret").into() }; look::label(ui, tr("studio.imap.address_heading")); me.secret(ui, &format!("{k}_user"), tr("studio.imap.address")); look::label(ui, tr("studio.services.password_heading")); me.secret(ui, &format!("{k}_password"), tr("studio.imap.password_hint"));
        });
        self.service(ui, "gmail", "Gmail", tr("studio.gmail.about"), json!({"label": "Urgent"}), |me, ui, v| {
            look::label(ui, tr("studio.gmail.label")); look::text(ui, v, "label", "Urgent"); for (k, t) in [("gmail_client_id", tr("studio.gmail.client_id")), ("gmail_client_secret", tr("studio.gmail.client_secret")), ("gmail_refresh_token", "REFRESH TOKEN")] { look::label(ui, t); me.secret(ui, k, ""); }
        });
    }

    // ---- Système ----

    fn system_section(&mut self, ui: &mut Ui) {
        look::title(ui, tr("studio.menu.system"), "");
        section(ui, tr("studio.system.language"), |ui| {
            let now = lang::index(s(&self.store.now.config, "lang")); let mut to = now; let all: Vec<_> = (0..LANGS.len()).map(|i| (i, lang::name(i))).collect();
            if look::choices(ui, &mut to, &all) && to != now { self.store.now.speak(LANGS[to].0) }
            small(ui, tr("studio.system.language_about"));
        });
        section(ui, "Dashboard", |ui| {
            let (c, t, small_) = self.status(); ui.horizontal(|ui| { let (r, _) = ui.allocate_exact_size(vec2(12.0, 16.0), Sense::hover()); ui.painter().circle_filled(r.center(), 5.0, c); ui.label(RichText::new(t).font(bold(15.0))); small(ui, &small_); });
            ui.horizontal(|ui| if self.eng.on { if plain(ui, tr("studio.dashboard.restart")).clicked() { self.engine("restart") } if plain(ui, tr("studio.dashboard.stop")).clicked() { self.engine("stop") } } else if primary(ui, tr("studio.dashboard.start")).clicked() { self.engine("start") });
            if !self.answers.contains_key("autostart") { self.answers.insert("autostart".into(), Value::Null); self.eng.ask("autostart", &["autostart", "state"], None) }
            let mut on = self.answers["autostart"]["on"] == true; if look::toggle(ui, &mut on, tr("studio.system.start_with_pc")).changed() { self.eng.ask("autostart", &["autostart", if on { "on" } else { "off" }], None) }
        });
        section(ui, tr("studio.system.my_settings"), |ui| {
            small(ui, tr("studio.system.settings_about"));
            ui.horizontal_wrapped(|ui| {
                let kind = tr("studio.system.settings_files");
                if plain(ui, tr("studio.system.export")).clicked() { self.eng.later("file:export", move || rfd::FileDialog::new().set_file_name("ipad2screen.json").add_filter(kind, &["json"]).save_file().map_or(Value::Null, |p| p.to_string_lossy().into_owned().into())) }
                if plain(ui, tr("studio.system.import")).clicked() { self.browse("import", kind, &["json"]) }
                if plain(ui, tr("studio.system.open_folder")).clicked() { open(&self.store.dir) }
            });
            if let Some(p) = self.take("export") { match self.store.export(Path::new(&p)) { Ok(()) => self.say(tr("studio.system.exported")), Err(e) => self.fail(e) } }
            if let Some(p) = self.take("import") { match self.store.import(Path::new(&p)) { Ok(()) => { self.page = 0; self.say(tr("studio.system.imported")) } Err(e) => self.fail(e) } }
            ui.collapsing(tr("studio.backup.heading"), |ui| for p in self.store.backups() {
                ui.horizontal(|ui| { let when = fs::metadata(&p).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map_or(String::new(), ago); if plain(ui, tr("studio.backup.restore")).clicked() { match self.store.import(&p) { Ok(()) => { self.page = 0; self.say(tr("studio.backup.restored")) } Err(e) => self.fail(e) } } ui.label(reason(file_name(&p.to_string_lossy()).split_once(' ').map_or("", |n| n.1))); small(ui, &when); });
            });
        });
        if model::WIN { section(ui, tr("studio.system.ipad_app"), |ui| { small(ui, tr("studio.system.ipad_app_about")); if plain(ui, tr("studio.system.install_ipad_app")).clicked() && !self.eng.wizard("--install-app") { self.fail(tr("studio.assistant_failed")) } }) }
        section(ui, tr("studio.system.log"), |ui| {
            if self.log.as_ref().is_none_or(|(t, _)| t.elapsed() > Duration::from_secs(2)) {
                let p = if model::WIN { self.store.dir.join("ipaddash.log") } else { crate::store::home_dir().join(".cache/ipaddash.log") }; let t = fs::read(p).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default(); let l: Vec<_> = t.lines().collect();
                self.log = Some((Instant::now(), l[l.len().saturating_sub(60)..].join("\n")));
            }
            let t = self.log.as_ref().map_or("", |l| l.1.as_str());
            egui::ScrollArea::vertical().id_salt("journal").max_height(220.0).stick_to_bottom(true).show(ui, |ui| ui.add(egui::Label::new(RichText::new(if t.is_empty() { tr("studio.empty") } else { t }).monospace().size(12.0).color(MUTED)).wrap()));
        });
        ui.label(RichText::new(format!("Ipad2Screen Studio {}", env!("CARGO_PKG_VERSION"))).color(MUTED).size(12.0)); ui.hyperlink_to(tr("studio.system.source_code"), env!("CARGO_PKG_REPOSITORY"));
        if self.store.home.join("dashboard/studio.py").exists() { return }
        ui.label(RichText::new(tr("studio.system.not_installed")).color(AMBER));
    }
}

/// Identifiant d'un son perso, comme dans `sounds.py`.
fn sound_id(file: &str) -> String { file.to_lowercase().split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit())).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-") }

fn ago(d: Duration) -> String { let m = d.as_secs() / 60; if m < 1 { tr("studio.backup.just_now").into() } else if m < 60 { tr_with("studio.backup.minutes_ago", &[("minutes", &m)]) } else if m < 1440 { tr_with("studio.backup.hours_ago", &[("hours", &(m / 60))]) } else { tr_with("studio.backup.days_ago", &[("days", &(m / 1440))]) } }

/// Raison d'une sauvegarde, lue dans le nom du fichier (en français sur le disque, voir `store.rs`).
fn reason(name: &str) -> &str { match name { "ouverture" => tr("studio.backup.on_opening"), "avant import" => tr("studio.backup.before_import"), n => n } }

fn open(p: &Path) { let _ = std::process::Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" }).arg(p).spawn(); }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() { assert!(same("Minecraft Rust", "minecraft-rust") && !same("Rust", "Trust")); assert_eq!(sound_id("Mon Rire.mp3"), "mon-rire-mp3"); assert_eq!((ago(Duration::from_secs(30)), ago(Duration::from_secs(7200))), ("à l'instant".into(), "il y a 2 h".into())) }
}
