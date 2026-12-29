use std::collections::{HashMap, HashSet};

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::data::{self, Drug};
use crate::scene3d::Scene;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Search,
    Detail,
    Interactions,
    Help,
}

pub struct InteractionPair {
    pub a: usize,
    pub b: usize,
    pub label: String,
}

pub struct App {
    pub drugs: Vec<Drug>,
    pub aliases: HashMap<String, usize>,
    pub query: String,
    pub editing: bool,
    pub filtered: Vec<usize>,
    pub selected: usize,
    pub list_offset: usize,
    pub detail_scroll: u16,
    pub inter_scroll: u16,
    pub screen: Screen,
    pub return_to: Screen,
    pub stack: Vec<usize>,
    pub pairs: Vec<InteractionPair>,
    pub scene: Scene,
    pub quit: bool,
    pub status: String,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    pub fn new() -> Self {
        let drugs = data::load();
        let aliases = data::alias_map(&drugs);
        let filtered = (0..drugs.len()).collect();
        Self {
            drugs,
            aliases,
            query: String::new(),
            editing: false,
            filtered,
            selected: 0,
            list_offset: 0,
            detail_scroll: 0,
            inter_scroll: 0,
            screen: Screen::Search,
            return_to: Screen::Search,
            stack: Vec::new(),
            pairs: Vec::new(),
            scene: Scene::new(),
            quit: false,
            status: String::new(),
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.scene.tick(dt);
    }

    pub fn current(&self) -> Option<&Drug> {
        self.filtered.get(self.selected).map(|&i| &self.drugs[i])
    }

    pub fn current_idx(&self) -> Option<usize> {
        self.filtered.get(self.selected).copied()
    }

    pub fn in_stack(&self, idx: usize) -> bool {
        self.stack.contains(&idx)
    }

    pub fn refilter(&mut self) {
        self.filtered = self
            .drugs
            .iter()
            .enumerate()
            .filter(|(_, d)| d.matches(&self.query))
            .map(|(i, _)| i)
            .collect();
        if self.selected >= self.filtered.len() {
            self.selected = self.filtered.len().saturating_sub(1);
        }
    }

    fn move_selection(&mut self, delta: isize) {
        if self.filtered.is_empty() {
            return;
        }
        let len = self.filtered.len() as isize;
        let next = (self.selected as isize + delta).rem_euclid(len);
        self.selected = next as usize;
    }

    fn toggle_stack(&mut self) {
        if let Some(idx) = self.current_idx() {
            if let Some(pos) = self.stack.iter().position(|&i| i == idx) {
                self.stack.remove(pos);
                self.status = format!("removed {} from stack", self.drugs[idx].name);
            } else {
                self.stack.push(idx);
                self.status = format!(
                    "added {} to stack ({} selected)",
                    self.drugs[idx].name,
                    self.stack.len()
                );
            }
        }
    }

    fn clear_stack(&mut self) {
        self.stack.clear();
        self.pairs.clear();
        self.status = "stack cleared".to_string();
    }

    pub fn recompute_pairs(&mut self) {
        let mut seen: HashSet<(usize, usize)> = HashSet::new();
        let mut pairs = Vec::new();
        for &a in &self.stack {
            for entry in &self.drugs[a].interactions {
                if let Some(b) = data::interaction_target(entry, &self.aliases) {
                    if b == a || !self.stack.contains(&b) {
                        continue;
                    }
                    let key = (a.min(b), a.max(b));
                    if seen.insert(key) {
                        pairs.push(InteractionPair {
                            a: key.0,
                            b: key.1,
                            label: entry.clone(),
                        });
                    }
                }
            }
        }
        self.pairs = pairs;
    }

    fn open_interactions(&mut self) {
        if self.stack.len() < 2 {
            self.status =
                "add at least 2 drugs to the stack (press 'a') to check interactions".into();
            return;
        }
        self.recompute_pairs();
        self.return_to = self.screen;
        self.inter_scroll = 0;
        self.screen = Screen::Interactions;
    }

    fn open_help(&mut self) {
        self.return_to = self.screen;
        self.screen = Screen::Help;
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
            return;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.quit = true;
            return;
        }
        match self.screen {
            Screen::Search => self.on_search_key(key),
            Screen::Detail => self.on_detail_key(key),
            Screen::Interactions => self.on_interactions_key(key),
            Screen::Help => self.screen = self.return_to,
        }
    }

    fn on_search_key(&mut self, key: KeyEvent) {
        if self.editing {
            match key.code {
                KeyCode::Esc => {
                    self.editing = false;
                    self.status = "type '/' to search".into();
                }
                KeyCode::Enter => self.editing = false,
                KeyCode::Backspace => {
                    self.query.pop();
                    self.selected = 0;
                    self.refilter();
                }
                KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                    self.query.push(c);
                    self.selected = 0;
                    self.refilter();
                }
                _ => {}
            }
            return;
        }

        match key.code {
            KeyCode::Char('/') => {
                self.editing = true;
                self.status = "search: type to filter, Enter/Esc to stop".into();
            }
            KeyCode::Char('j') | KeyCode::Down => self.move_selection(1),
            KeyCode::Char('k') | KeyCode::Up => self.move_selection(-1),
            KeyCode::PageDown => self.move_selection(8),
            KeyCode::PageUp => self.move_selection(-8),
            KeyCode::Home => self.selected = 0,
            KeyCode::End => self.selected = self.filtered.len().saturating_sub(1),
            KeyCode::Enter => {
                if self.current().is_some() {
                    self.detail_scroll = 0;
                    self.screen = Screen::Detail;
                }
            }
            KeyCode::Char('a') | KeyCode::Char(' ') => self.toggle_stack(),
            KeyCode::Char('i') => self.open_interactions(),
            KeyCode::Char('x') => self.clear_stack(),
            KeyCode::Char('m') => {
                self.scene.cycle();
                self.status = format!("3D model: {}", self.scene.name());
            }
            KeyCode::Char('d') => {
                self.scene.toggle_dots();
                self.status = format!("render style: {}", self.scene.style_name());
            }
            KeyCode::Char('r') => {
                self.scene.auto = !self.scene.auto;
                self.status = if self.scene.auto {
                    "rotation: on".into()
                } else {
                    "rotation: paused".into()
                };
            }
            KeyCode::Char('?') => self.open_help(),
            KeyCode::Char('q') => {
                if !self.query.is_empty() {
                    self.query.clear();
                    self.refilter();
                    self.status = "search cleared".into();
                } else {
                    self.quit = true;
                }
            }
            KeyCode::Esc if !self.query.is_empty() => {
                self.query.clear();
                self.refilter();
            }
            _ => {}
        }
    }

    fn on_detail_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Backspace | KeyCode::Left => self.screen = Screen::Search,
            KeyCode::Char('q') => self.screen = Screen::Search,
            KeyCode::Char('j') | KeyCode::Down => {
                self.detail_scroll = self.detail_scroll.saturating_add(1)
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.detail_scroll = self.detail_scroll.saturating_sub(1)
            }
            KeyCode::PageDown => self.detail_scroll = self.detail_scroll.saturating_add(10),
            KeyCode::PageUp => self.detail_scroll = self.detail_scroll.saturating_sub(10),
            KeyCode::Char('a') => self.toggle_stack(),
            KeyCode::Char('i') => self.open_interactions(),
            KeyCode::Char('m') => {
                self.scene.cycle();
                self.status = format!("3D model: {}", self.scene.name());
            }
            KeyCode::Char('d') => {
                self.scene.toggle_dots();
                self.status = format!("render style: {}", self.scene.style_name());
            }
            KeyCode::Char('r') => {
                self.scene.auto = !self.scene.auto;
                self.status = if self.scene.auto {
                    "rotation: on".into()
                } else {
                    "rotation: paused".into()
                };
            }
            KeyCode::Char('?') => self.open_help(),
            _ => {}
        }
    }

    fn on_interactions_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Backspace | KeyCode::Left | KeyCode::Char('q') => {
                self.screen = self.return_to;
            }
            KeyCode::Char('j') | KeyCode::Down => {
                self.inter_scroll = self.inter_scroll.saturating_add(1)
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.inter_scroll = self.inter_scroll.saturating_sub(1)
            }
            KeyCode::Char('c') => {
                self.clear_stack();
                self.screen = Screen::Search;
            }
            KeyCode::Char('m') => {
                self.scene.cycle();
                self.status = format!("3D model: {}", self.scene.name());
            }
            KeyCode::Char('d') => {
                self.scene.toggle_dots();
                self.status = format!("render style: {}", self.scene.style_name());
            }
            KeyCode::Char('r') => {
                self.scene.auto = !self.scene.auto;
                self.status = if self.scene.auto {
                    "rotation: on".into()
                } else {
                    "rotation: paused".into()
                };
            }
            KeyCode::Char('?') => self.open_help(),
            _ => {}
        }
    }
}
