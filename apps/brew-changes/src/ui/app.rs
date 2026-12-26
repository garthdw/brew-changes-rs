use std::collections::{HashMap, VecDeque};

use image::DynamicImage;
use ratatui::layout::Size;
use ratatui::text::Line;
use ratatui_image::picker::Picker;
use ratatui_image::sliced::SlicedProtocol;
use ratatui_image::{FilterType, Resize};

use super::keys::{Action, Keymap};
use super::markdown::{ImageSlot, Link};
use super::theme::Theme;
use super::{markdown, view};
use brew_changes_core::forges::{Changelog, Commits, Releases, Source, Stage};

const HEADER_LINES: u16 = 2;
pub(super) const FOOTER_LINES: u16 = 2;
const MAX_BODY_WIDTH: usize = 96;
const MAX_IMAGE_HEIGHT: u16 = 20;
pub(super) const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;
// Frame margin, border and padding around a body.
const FRAME_CHROME: usize = 6;
const UPGRADE_ERROR_LINES: usize = 40;
const UPGRADE_ALL_QUEUED: &str = "Upgrade all will start when the running upgrade finishes.";
const UPGRADE_ALL_CANCELLED: &str = "Upgrade all cancelled.";

#[derive(Debug, Default, Clone)]
pub struct Item {
    pub name: String,
    pub is_cask: bool,
    pub installed: String,
    pub current: String,
    pub homepage: String,
    pub source: Source,
    pub changelog_filename: Option<String>,
    pub expanded: bool,
    pub loading_stage: Option<Stage>,
    pub body: Option<String>,
    pub upgrade: Upgrade,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum Upgrade {
    #[default]
    Idle,
    Queued,
    Running,
    Done,
    Failed(String),
}

impl Item {
    pub fn changelog_url(&self) -> Option<String> {
        if !self.source.manual_url.is_empty() {
            return Some(self.source.manual_url.clone());
        }
        match &self.changelog_filename {
            Some(filename) => self.source.file_url(filename),
            None => self.source.releases_url(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Quit,
    UpgradeAll,
}

pub struct LoadedImage {
    pub image: DynamicImage,
    pub max_width: u16,
    pub protocol: SlicedProtocol,
}

impl std::fmt::Debug for LoadedImage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let size = self.protocol.size();
        write!(formatter, "LoadedImage({}x{})", size.width, size.height)
    }
}

pub(super) fn encode_image(
    picker: &Picker,
    image: DynamicImage,
    max_width: u16,
) -> Option<LoadedImage> {
    let max_width = max_width.max(1);
    let protocol = SlicedProtocol::new_with_resize(
        picker,
        image.clone(),
        Size::new(max_width, MAX_IMAGE_HEIGHT),
        Resize::Fit(Some(FilterType::Triangle)),
    )
    .ok()?;
    let size = protocol.size();
    if size.width == 0 || size.height == 0 {
        return None;
    }
    Some(LoadedImage {
        image,
        max_width,
        protocol,
    })
}

#[derive(Debug)]
pub enum Message {
    Key(String),
    Resize {
        width: u16,
        height: u16,
    },
    Stage {
        index: usize,
        stage: Stage,
    },
    Fetched {
        index: usize,
        body: String,
        filename: Option<String>,
    },
    ImageLoaded {
        url: String,
        image: Option<LoadedImage>,
    },
    UpgradeDone {
        index: usize,
        error: Option<String>,
    },
    /// A background action failed with nothing else to show it on.
    Notice(String),
    Tick,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Effect {
    Fetch(usize),
    FetchImage { url: String, max_width: u16 },
    Upgrade(usize),
    Open(String),
}

pub struct App {
    pub items: Vec<Item>,
    pub cursor: usize,
    pub keymap: Keymap,
    pub theme: Theme,
    /// Every theme the picker offers, by name.
    pub themes: Vec<(String, Theme)>,
    /// The kept theme's index in `themes`, tracked rather than found by value
    /// as a custom theme can equal the built-in it starts from.
    pub active: usize,
    pub popup: Option<Popup>,
    /// Shown in place of the footer hints until the next key press.
    pub notice: Option<String>,
    pub outcome: Option<Outcome>,
    pub width: u16,
    pub height: u16,
    pub offset: usize,
    pub spinner: usize,
    pub line_count: usize,
    /// Line offset of each item's header.
    pub item_lines: Vec<usize>,
    /// Items marked `Upgrade::Queued`, in the order they were asked for.
    upgrade_queue: VecDeque<usize>,
    /// Exit to upgrade all once the running upgrade finishes, which also
    /// covers anything still queued.
    pub upgrade_all_after: bool,
    /// Collapsed bodies stay cached so re-expanding doesn't re-render.
    body_cache: HashMap<usize, Body>,
    /// Native graphics protocol picker when the terminal supports inline images.
    pub image_picker: Option<Picker>,
    images: HashMap<String, ImageState>,
}

enum ImageState {
    Loading,
    Ready(LoadedImage),
    Failed,
}

#[derive(Debug, PartialEq)]
pub enum Popup {
    Help,
    /// The scroll offset.
    Licences(usize),
    /// The highlighted theme's index, applied as a preview; cancelling
    /// restores `active`. Nothing is saved.
    Theme(usize),
    /// Asked before quitting while an upgrade runs.
    ConfirmQuit,
}

/// Lines are only rebuilt when their inputs change, since bodies can run to
/// thousands of lines and `refresh` runs on every tick while busy. Entries are
/// removed wherever an item's body or upgrade failure changes.
#[derive(Default)]
struct Body {
    wrap: usize,
    active: bool,
    framed: Vec<Line<'static>>,
    links: Vec<Link>,
    images: Vec<ImageSlot>,
    image_urls: Vec<String>,
}

impl App {
    pub fn new(
        items: Vec<Item>,
        keymap: Keymap,
        themes: Vec<(String, Theme)>,
        active: usize,
    ) -> Self {
        Self {
            items,
            cursor: 0,
            keymap,
            theme: themes
                .get(active)
                .map_or_else(Theme::default_dark, |&(_, theme)| theme),
            themes,
            active,
            popup: None,
            notice: None,
            outcome: None,
            width: 0,
            height: 1,
            offset: 0,
            spinner: 0,
            line_count: 0,
            item_lines: vec![],
            upgrade_queue: VecDeque::new(),
            upgrade_all_after: false,
            body_cache: HashMap::new(),
            image_picker: None,
            images: HashMap::new(),
        }
    }

    pub fn with_image_picker(mut self, picker: Option<Picker>) -> Self {
        self.image_picker = picker;
        self
    }

    pub fn busy(&self) -> bool {
        self.upgrading() || self.items.iter().any(|item| item.loading_stage.is_some())
    }

    pub fn update(&mut self, message: Message) -> Vec<Effect> {
        match message {
            Message::Resize { width, height } => {
                self.width = width;
                self.height = height.saturating_sub(HEADER_LINES + FOOTER_LINES).max(1);
                self.refresh();
                self.scroll_to_cursor();
            }
            Message::Key(key) => {
                self.notice = None;
                return self.key(&key);
            }
            Message::Notice(notice) => self.notice = Some(notice),
            Message::Stage { index, stage } => {
                if let Some(item) = self.items.get_mut(index) {
                    item.loading_stage = Some(stage);
                    self.refresh();
                }
            }
            Message::Fetched {
                index,
                body,
                filename,
            } => {
                if let Some(item) = self.items.get_mut(index) {
                    item.body = Some(if item.installed == item.current {
                        format!(
                            "_A Homebrew rebuild of {} with no upstream version change; these are the notes you already have._\n\n{body}",
                            item.current
                        )
                    } else {
                        body
                    });
                    item.changelog_filename = filename;
                    item.loading_stage = None;
                    self.body_cache.remove(&index);
                    self.refresh();
                    return self.pending_image_effects();
                }
            }
            Message::ImageLoaded { url, image } => {
                self.images.insert(
                    url.clone(),
                    image.map_or(ImageState::Failed, ImageState::Ready),
                );
                self.body_cache
                    .retain(|_, body| !body.image_urls.iter().any(|existing| existing == &url));
                self.refresh();
            }
            Message::UpgradeDone { index, error } => {
                if let Some(item) = self.items.get_mut(index) {
                    item.upgrade = error.map_or(Upgrade::Done, Upgrade::Failed);
                    self.body_cache.remove(&index);
                    if self.upgrade_all_after {
                        self.outcome = Some(Outcome::UpgradeAll);
                        return vec![];
                    }
                    let next = self.upgrade_queue.pop_front();
                    if let Some(next) = next
                        && let Some(item) = self.items.get_mut(next)
                    {
                        item.upgrade = Upgrade::Running;
                    }
                    self.refresh();
                    return next.map(Effect::Upgrade).into_iter().collect();
                }
            }
            Message::Tick => {
                if self.busy() {
                    self.spinner = self.spinner.wrapping_add(1);
                    self.refresh();
                }
            }
        }
        vec![]
    }

    fn key(&mut self, key: &str) -> Vec<Effect> {
        match self.popup.take() {
            Some(Popup::Help) if key == "l" => self.popup = Some(Popup::Licences(0)),
            Some(Popup::Help) => {}
            Some(Popup::Licences(offset)) => {
                self.popup = self.licences_key(key, offset).map(Popup::Licences);
            }
            Some(Popup::Theme(selected)) => self.theme_picker_key(key, selected),
            // A repeated quit key confirms, so ctrl+c twice always exits.
            Some(Popup::ConfirmQuit)
                if key == "y" || self.keymap.lookup(key) == Some(Action::Quit) =>
            {
                self.outcome = Some(Outcome::Quit);
            }
            Some(Popup::ConfirmQuit) => {}
            None => return self.main_key(key),
        }
        vec![]
    }

    fn main_key(&mut self, key: &str) -> Vec<Effect> {
        let Some(action) = self.keymap.lookup(key) else {
            return vec![];
        };
        match action {
            Action::Help => self.popup = Some(Popup::Help),
            Action::PickTheme => self.popup = Some(Popup::Theme(self.active)),
            // Exiting could interrupt the running `brew upgrade` mid-install.
            Action::Quit if self.upgrading() => self.popup = Some(Popup::ConfirmQuit),
            // Concurrent `brew upgrade`s contend for Homebrew's locks.
            Action::UpgradeAll if self.upgrading() => {
                self.upgrade_all_after = !self.upgrade_all_after;
                let notice = if self.upgrade_all_after {
                    UPGRADE_ALL_QUEUED
                } else {
                    UPGRADE_ALL_CANCELLED
                };
                self.notice = Some(notice.into());
            }
            Action::UpgradeCurrent if self.upgrading() => {
                let cursor = self.cursor;
                let Some(item) = self.items.get_mut(cursor) else {
                    return vec![];
                };
                match item.upgrade {
                    Upgrade::Idle | Upgrade::Failed(_) => {
                        item.upgrade = Upgrade::Queued;
                        self.upgrade_queue.push_back(cursor);
                    }
                    Upgrade::Queued => {
                        item.upgrade = Upgrade::Idle;
                        self.upgrade_queue.retain(|&queued| queued != cursor);
                    }
                    Upgrade::Running | Upgrade::Done => return vec![],
                }
                self.body_cache.remove(&cursor);
                self.refresh();
            }
            Action::Quit => self.outcome = Some(Outcome::Quit),
            Action::UpgradeAll => self.outcome = Some(Outcome::UpgradeAll),
            _ => return self.item_key(action),
        }
        vec![]
    }

    /// Quit cancels rather than exiting, as the picker is a modal.
    fn theme_picker_key(&mut self, key: &str, mut selected: usize) {
        let action = self.keymap.lookup(key);
        match action {
            Some(Action::MoveUp | Action::PrevItem) => {
                selected = selected.saturating_sub(1);
            }
            Some(Action::MoveDown | Action::NextItem) => {
                selected = (selected + 1).min(self.themes.len().saturating_sub(1));
            }
            Some(Action::ToggleExpand) => return self.active = selected,
            Some(Action::Quit | Action::PickTheme) => return self.preview(self.active),
            _ if key == "esc" => return self.preview(self.active),
            _ => {}
        }
        self.preview(selected);
        self.popup = Some(Popup::Theme(selected));
    }

    /// The new scroll offset, or None once closed. Scrolling stops when the
    /// last line is in view, so scrolling back up responds straight away.
    fn licences_key(&self, key: &str, offset: usize) -> Option<usize> {
        // Popups stop above the footer.
        let page = usize::from((self.height + HEADER_LINES).saturating_sub(view::POPUP_CHROME));
        let half = (page / 2).max(1);
        let offset = match (self.keymap.lookup(key), key) {
            (Some(Action::Quit | Action::Help), _) | (_, "esc") => return None,
            (Some(Action::MoveUp | Action::PrevItem), _) => offset.saturating_sub(1),
            (Some(Action::MoveDown | Action::NextItem), _) => offset + 1,
            (Some(Action::HalfPageUp), _) => offset.saturating_sub(half),
            (Some(Action::HalfPageDown), _) => offset + half,
            (Some(Action::PageUp), _) => offset.saturating_sub(page),
            (Some(Action::PageDown), _) | (_, "space") => offset + page,
            _ => offset,
        };
        Some(offset.min(view::LICENCES.len().saturating_sub(page)))
    }

    /// Cached bodies hold styled lines, so they're rebuilt in the new theme.
    fn preview(&mut self, index: usize) {
        let Some(&(_, theme)) = self.themes.get(index) else {
            return;
        };
        if theme != self.theme {
            self.theme = theme;
            self.body_cache.clear();
            self.refresh();
        }
    }

    fn upgrading(&self) -> bool {
        self.items
            .iter()
            .any(|item| item.upgrade == Upgrade::Running)
    }

    fn item_key(&mut self, action: Action) -> Vec<Effect> {
        let cursor = self.cursor;
        let Some(item) = self.items.get_mut(cursor) else {
            return vec![];
        };
        match action {
            Action::MoveUp => self.step_up(),
            Action::MoveDown => self.step_down(),
            Action::PrevItem => self.move_cursor(-1),
            Action::NextItem => self.move_cursor(1),
            Action::HalfPageUp => self.scroll_by(-(self.half_page() as isize)),
            Action::HalfPageDown => self.scroll_by(self.half_page() as isize),
            Action::PageUp => self.scroll_by(-(self.height.max(1) as isize)),
            Action::PageDown => self.scroll_by(self.height.max(1) as isize),
            Action::ToggleExpand => {
                item.expanded = !item.expanded;
                let fetch = item.expanded && item.body.is_none() && item.loading_stage.is_none();
                if fetch {
                    item.loading_stage = Some(Stage::Changelog);
                }
                self.refresh();
                self.scroll_to_cursor();
                if fetch {
                    return vec![Effect::Fetch(cursor)];
                }
                return self.pending_image_effects();
            }
            Action::OpenHomepage => {
                return Some(item.homepage.clone())
                    .filter(|homepage| !homepage.is_empty())
                    .or_else(|| item.source.repo_url())
                    .map(Effect::Open)
                    .into_iter()
                    .collect();
            }
            Action::OpenGithub => {
                return item
                    .source
                    .repo_url()
                    .map(Effect::Open)
                    .into_iter()
                    .collect();
            }
            Action::OpenChangelog => {
                return item.changelog_url().map(Effect::Open).into_iter().collect();
            }
            Action::UpgradeCurrent => {
                if item.upgrade == Upgrade::Done {
                    return vec![];
                }
                item.upgrade = Upgrade::Running;
                self.body_cache.remove(&cursor);
                self.refresh();
                self.scroll_to_cursor();
                return vec![Effect::Upgrade(cursor)];
            }
            Action::Help | Action::Quit | Action::UpgradeAll | Action::PickTheme => {}
        }
        vec![]
    }

    fn half_page(&self) -> usize {
        (self.height as usize / 2).max(1)
    }

    pub fn item_span(&self, index: usize) -> Option<(usize, usize)> {
        let &start = self.item_lines.get(index)?;
        let end = self
            .item_lines
            .get(index + 1)
            .copied()
            .unwrap_or(self.line_count);
        Some((start, end))
    }

    fn item_at_line(&self, line: usize) -> Option<usize> {
        if self.item_lines.is_empty() {
            return None;
        }
        Some(
            self.item_lines
                .partition_point(|&start| start <= line)
                .saturating_sub(1),
        )
    }

    fn step_down(&mut self) {
        let Some((_, end)) = self.item_span(self.cursor) else {
            return;
        };
        let height = self.height as usize;
        if end > self.offset.saturating_add(height) && self.offset < self.max_offset() {
            self.offset += 1;
            return;
        }
        if self.cursor + 1 < self.items.len() {
            self.cursor += 1;
            self.refresh();
            self.scroll_to_cursor();
        }
    }

    fn step_up(&mut self) {
        let Some((start, _)) = self.item_span(self.cursor) else {
            return;
        };
        if self.offset > start {
            self.offset -= 1;
            return;
        }
        if self.cursor > 0 {
            self.cursor -= 1;
            self.refresh();
            // Land at the bottom of an expanded previous item instead of jumping to its header.
            if let Some((_, prev_end)) = self.item_span(self.cursor) {
                self.scroll_to_line(prev_end.saturating_sub(1));
            }
        }
    }

    fn scroll_by(&mut self, delta: isize) {
        if self.items.is_empty() {
            return;
        }
        self.offset = self
            .offset
            .saturating_add_signed(delta)
            .min(self.max_offset());
        let height = self.height as usize;
        let view_end = self.offset.saturating_add(height);
        let still_visible = self
            .item_span(self.cursor)
            .is_some_and(|(start, end)| start < view_end && end > self.offset);
        if !still_visible {
            let anchor = if delta >= 0 {
                self.offset
            } else {
                view_end.saturating_sub(1)
            };
            if let Some(index) = self.item_at_line(anchor)
                && index != self.cursor
            {
                self.cursor = index;
                self.refresh();
            }
        }
    }

    fn move_cursor(&mut self, delta: isize) {
        if self.items.is_empty() {
            return;
        }
        let next = self
            .cursor
            .saturating_add_signed(delta)
            .min(self.items.len() - 1);
        if next != self.cursor {
            self.cursor = next;
            self.refresh();
        }
        self.scroll_to_cursor();
    }

    fn max_offset(&self) -> usize {
        self.line_count.saturating_sub(self.height as usize)
    }

    pub fn scroll_to_cursor(&mut self) {
        let Some(&target) = self.item_lines.get(self.cursor) else {
            return;
        };
        self.scroll_to_line(target);
    }

    fn scroll_to_line(&mut self, target: usize) {
        let height = self.height as usize;
        if target < self.offset {
            self.offset = target;
        } else if target >= self.offset.saturating_add(height) {
            self.offset = target + 1 - height;
        }
        self.offset = self.offset.min(self.max_offset());
    }

    fn body_wrap(&self) -> usize {
        (self.width as usize)
            .saturating_sub(FRAME_CHROME)
            .min(MAX_BODY_WIDTH)
    }

    fn pending_image_effects(&mut self) -> Vec<Effect> {
        if self.image_picker.is_none() {
            return vec![];
        }
        let max_width = u16::try_from(self.body_wrap()).unwrap_or(u16::MAX).max(1);
        let mut effects = vec![];
        for (index, item) in self.items.iter().enumerate() {
            if !item.expanded {
                continue;
            }
            let Some(body) = self.body_cache.get(&index) else {
                continue;
            };
            for url in &body.image_urls {
                if !self.images.contains_key(url) {
                    self.images.insert(url.clone(), ImageState::Loading);
                    effects.push(Effect::FetchImage {
                        url: url.clone(),
                        max_width,
                    });
                }
            }
        }
        effects
    }

    pub fn refresh(&mut self) {
        let wrap = self.body_wrap();
        let max_width = u16::try_from(wrap).unwrap_or(u16::MAX).max(1);
        if let Some(picker) = &self.image_picker {
            for state in self.images.values_mut() {
                if let ImageState::Ready(loaded) = state
                    && loaded.max_width != max_width
                    && let Some(reencoded) = encode_image(picker, loaded.image.clone(), max_width)
                {
                    *loaded = reencoded;
                }
            }
        }
        let image_sizes: HashMap<String, Size> = self
            .images
            .iter()
            .filter_map(|(url, state)| match state {
                ImageState::Ready(loaded) => Some((url.clone(), loaded.protocol.size())),
                ImageState::Loading | ImageState::Failed => None,
            })
            .collect();
        self.item_lines.clear();
        let mut line = 0;
        for (index, item) in self.items.iter().enumerate() {
            self.item_lines.push(line);
            line += 1;
            if !item.expanded {
                continue;
            }
            let loading = item.loading_stage.as_ref();
            let body = self.body_cache.entry(index).or_default();
            // `framed` is never empty once built, as it includes the border.
            // While loading the body is at most an upgrade failure, so
            // re-rendering it for each spinner frame is cheap. Loading ends
            // only in `Fetched`, which drops the entry.
            let active = index == self.cursor;
            if body.framed.is_empty()
                || body.wrap != wrap
                || body.active != active
                || loading.is_some()
            {
                let source = body_markdown(item);
                let rendered = markdown::render(&source, wrap, &self.theme, &image_sizes);
                let border = if active {
                    self.theme.accent
                } else {
                    self.theme.border
                };
                (body.framed, body.links, body.images) = view::frame_body(
                    rendered.lines,
                    rendered.links,
                    rendered.images,
                    loading,
                    self.spinner,
                    &self.theme,
                    border,
                );
                body.image_urls = rendered.image_urls;
                body.wrap = wrap;
                body.active = active;
            }
            line += body.framed.len();
        }
        self.line_count = line;
        self.offset = self.offset.min(self.max_offset());
    }

    pub fn body_lines(&self, index: usize) -> &[Line<'static>] {
        self.body(index).map_or(&[], |body| &body.framed)
    }

    pub fn body_links(&self, index: usize) -> &[Link] {
        self.body(index).map_or(&[], |body| &body.links)
    }

    pub fn body_images(&self, index: usize) -> &[ImageSlot] {
        self.body(index).map_or(&[], |body| &body.images)
    }

    pub fn image_protocol(&self, url: &str) -> Option<&SlicedProtocol> {
        match self.images.get(url) {
            Some(ImageState::Ready(loaded)) => Some(&loaded.protocol),
            _ => None,
        }
    }

    fn body(&self, index: usize) -> Option<&Body> {
        match (self.items.get(index), self.body_cache.get(&index)) {
            (Some(item), Some(body)) if item.expanded => Some(body),
            _ => None,
        }
    }
}

fn body_markdown(item: &Item) -> String {
    // A tilde fence, since brew's output may itself contain backtick fences.
    let failure = match &item.upgrade {
        Upgrade::Failed(error) => {
            let lines: Vec<&str> = error.lines().collect();
            let tail = lines[lines.len().saturating_sub(UPGRADE_ERROR_LINES)..].join("\n");
            format!("**Upgrade failed:**\n\n~~~~\n{tail}\n~~~~\n\n")
        }
        _ => String::new(),
    };
    failure + item.body.as_deref().unwrap_or_default()
}

pub fn changelog_body(item: &Item, changelog: &Changelog) -> String {
    let manual = &item.source.manual_url;
    let forge = item.source.forge_name();
    let releases = item.source.releases_label();
    match changelog {
        Changelog::NoSource => {
            "No repository could be resolved for this package; changelog unavailable.".into()
        }
        Changelog::ManualHtmlWithoutVersion => format!(
            "The configured changelog is an HTML page that doesn't appear to document {}.\n\nKnown changelog: {manual}",
            item.current
        ),
        Changelog::ManualFailed(error) => format!(
            "Could not fetch the configured changelog URL.\n\n{error:#}\n\nKnown changelog: {manual}"
        ),
        Changelog::Manual { section, .. } => format!("(from {manual})\n\n{section}"),
        Changelog::File {
            filename, section, ..
        } => format!("(from {filename})\n\n{section}"),
        Changelog::Releases {
            result: Ok(Releases { list, found }),
            ..
        } if !list.is_empty() => {
            let mut text = if *found {
                String::new()
            } else {
                format!(
                    "No {forge} release matches {}; showing the newest instead.\n\n",
                    item.current
                )
            };
            text += &format!("(from {releases})\n\n");
            for release in list {
                let date = if release.published_at.is_empty() {
                    "unknown date"
                } else {
                    &release.published_at
                };
                let body = if release.lacks_notes() {
                    "_no release notes_"
                } else {
                    &release.body
                };
                text += &format!("### {} ({date})\n\n{body}\n\n", release.tag_name);
            }
            text
        }
        Changelog::Releases {
            result: Err(error), ..
        } => format!("Could not fetch {releases}.\n\n{error:#}"),
        Changelog::Releases {
            fallback_file,
            file_error: Some(error),
            ..
        } => format!(
            "Could not fetch {}, and no {forge} release matches {}.\n\n{error:#}",
            fallback_file
                .as_deref()
                .unwrap_or("the repository's file listing"),
            item.current
        ),
        Changelog::Releases {
            fallback_file: Some(filename),
            ..
        } => format!(
            "{filename} doesn't document {}, and no {forge} release matches it.",
            item.current
        ),
        Changelog::Releases { result: Ok(_), .. } if item.source.prereleases_only => {
            format!("No {forge} pre-releases found for this package.")
        }
        Changelog::Releases { .. } => {
            format!("No changelog file or {releases} found for this package.")
        }
        Changelog::Commits(Ok(Commits { list, .. })) if list.is_empty() => {
            "No commits found between these versions.".into()
        }
        Changelog::Commits(Ok(Commits { list, truncated })) => {
            let repo_url = item.source.repo_url().unwrap_or_default();
            let mut text = if *truncated {
                format!(
                    "Showing the newest {} commits; older ones were cut.\n\n",
                    list.len()
                )
            } else {
                String::new()
            };
            text += "(from GitHub commits)\n\n";
            for commit in list {
                text += &format!(
                    "- {} ([{}]({repo_url}/commit/{}), {})\n",
                    commit.subject,
                    commit.sha.get(..7).unwrap_or(&commit.sha),
                    commit.sha,
                    commit.date.get(..10).unwrap_or(&commit.date)
                );
            }
            text
        }
        Changelog::Commits(Err(error)) => format!("Could not fetch GitHub commits.\n\n{error:#}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::ThemeConfig;
    use brew_changes_core::forges::{Commit, Commits, GitHub, GitLab, Release};

    fn items(n: usize) -> Vec<Item> {
        (0..n)
            .map(|i| Item {
                name: format!("pkg{i}"),
                installed: "1.0".into(),
                current: "2.0".into(),
                ..Default::default()
            })
            .collect()
    }

    fn ready(items: Vec<Item>) -> App {
        let mut app = App::new(items, Keymap::default(), ThemeConfig::default().themes(), 0);
        app.update(Message::Resize {
            width: 80,
            height: 14,
        });
        app
    }

    fn key(app: &mut App, k: &str) -> Vec<Effect> {
        app.update(Message::Key(k.into()))
    }

    fn line_text(app: &App) -> String {
        view::lines_in(app, 0..app.line_count)
            .iter()
            .map(|line| line.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn picked(app: &App) -> Option<usize> {
        match app.popup {
            Some(Popup::Theme(selected)) => Some(selected),
            _ => None,
        }
    }

    #[test]
    fn theme_picker_previews_keeps_and_cancels() {
        let mut app = ready(items(1));
        let original = app.theme;
        key(&mut app, "t");
        assert_eq!(picked(&app), Some(0));
        key(&mut app, "j");
        assert_eq!(picked(&app), Some(1));
        assert_eq!(app.theme, app.themes[1].1);
        key(&mut app, "esc");
        assert_eq!(picked(&app), None);
        assert_eq!(app.theme, original);

        key(&mut app, "t");
        key(&mut app, "k");
        assert_eq!(picked(&app), Some(0));
        for _ in 0..app.themes.len() + 1 {
            key(&mut app, "down");
        }
        assert_eq!(picked(&app), Some(app.themes.len() - 1));
        key(&mut app, "up");
        key(&mut app, "enter");
        assert_eq!(picked(&app), None);
        assert_eq!(app.theme, app.themes[app.themes.len() - 2].1);
        assert!(!app.items[0].expanded);
    }

    #[test]
    fn theme_picker_reopens_on_the_kept_theme_not_an_identical_one() {
        let mut app = ready(items(1));
        app.themes.push(("zed".into(), Theme::default_light()));
        key(&mut app, "t");
        for _ in 1..app.themes.len() {
            key(&mut app, "j");
        }
        key(&mut app, "enter");
        key(&mut app, "t");
        assert_eq!(picked(&app), Some(app.themes.len() - 1));
    }

    #[test]
    fn quit_in_theme_picker_cancels_instead_of_quitting() {
        let mut app = ready(items(1));
        let original = app.theme;
        key(&mut app, "t");
        key(&mut app, "j");
        key(&mut app, "q");
        assert_eq!(picked(&app), None);
        assert_eq!(app.outcome, None);
        assert_eq!(app.theme, original);
    }

    #[test]
    fn theme_change_rerenders_cached_bodies() {
        let mut item = items(1).remove(0);
        item.body = Some("notes".into());
        item.expanded = true;
        let mut app = ready(vec![item]);
        let border = |app: &App| app.body_lines(0)[0].spans[1].style;
        assert_eq!(border(&app), app.theme.accent);
        let light = app
            .themes
            .iter()
            .position(|(name, _)| name == "InspiredGitHub");
        key(&mut app, "t");
        for _ in 0..light.unwrap_or_default() {
            key(&mut app, "j");
        }
        assert_eq!(border(&app), Theme::default_light().accent);
    }

    #[test]
    fn active_expanded_body_uses_accent_border_and_updates_on_cursor_move() {
        let mut two = items(2);
        two[0].expanded = true;
        two[0].body = Some("first".into());
        two[1].expanded = true;
        two[1].body = Some("second".into());
        let mut app = ready(two);
        app.refresh();
        let border = |app: &App, index| app.body_lines(index)[0].spans[1].style;
        assert_eq!(border(&app, 0), app.theme.accent);
        assert_eq!(border(&app, 1), app.theme.border);

        key(&mut app, "J");
        assert_eq!(app.cursor, 1);
        assert_eq!(border(&app, 0), app.theme.border);
        assert_eq!(border(&app, 1), app.theme.accent);
    }

    #[test]
    fn cursor_clamps_at_bounds() {
        let mut app = ready(items(3));
        app.move_cursor(-5);
        assert_eq!(app.cursor, 0);
        app.move_cursor(10);
        assert_eq!(app.cursor, 2);
    }

    #[test]
    fn empty_list_ignores_navigation_and_actions() {
        let mut app = ready(vec![]);
        for k in ["down", "j", "enter", "u", "o", "g", "c"] {
            assert!(key(&mut app, k).is_empty(), "{k}");
        }
        assert_eq!(app.cursor, 0);
        assert_eq!(app.outcome, None);
    }

    #[test]
    fn arrow_and_jk_move_identically_when_collapsed() {
        let mut app = ready(items(3));
        key(&mut app, "down");
        assert_eq!(app.cursor, 1);
        key(&mut app, "j");
        assert_eq!(app.cursor, 2);
        key(&mut app, "up");
        assert_eq!(app.cursor, 1);
        key(&mut app, "k");
        assert_eq!(app.cursor, 0);
    }

    #[test]
    fn jump_keys_skip_expanded_body() {
        let mut app = ready(items(3));
        app.items[0].expanded = true;
        app.items[0].body = Some("line\n\n".repeat(50));
        app.refresh();
        key(&mut app, "J");
        assert_eq!(app.cursor, 1);
        key(&mut app, "K");
        assert_eq!(app.cursor, 0);
        assert_eq!(app.offset, 0);
        key(&mut app, "}");
        assert_eq!(app.cursor, 1);
        key(&mut app, "{");
        assert_eq!(app.cursor, 0);
    }

    #[test]
    fn jk_and_arrows_scroll_expanded_and_hand_off() {
        let mut app = ready(items(3));
        app.height = 5;
        app.items[1].expanded = true;
        // Separate paragraphs so markdown keeps them on distinct lines.
        app.items[1].body = Some(
            (0..10)
                .map(|i| format!("l{i}"))
                .collect::<Vec<_>>()
                .join("\n\n"),
        );
        app.refresh();
        let (item1_start, item1_end) = app.item_span(1).unwrap();
        assert_eq!(item1_start, 1);

        // Down from collapsed item 0 lands on item 1 header.
        key(&mut app, "j");
        assert_eq!((app.cursor, app.offset), (1, 0));

        // Down scrolls through item 1 until its last line is visible.
        key(&mut app, "down");
        assert_eq!((app.cursor, app.offset), (1, 1));
        while app.offset + usize::from(app.height) < item1_end {
            key(&mut app, "j");
            assert_eq!(app.cursor, 1);
        }
        assert_eq!(app.offset + app.height as usize, item1_end);

        // Next down advances to item 2.
        key(&mut app, "down");
        assert_eq!(app.cursor, 2);
        assert_eq!(app.offset + app.height as usize, item1_end + 1);

        // Up from item 2 hands off to item 1 without jumping to its header.
        key(&mut app, "k");
        assert_eq!(app.cursor, 1);
        assert!(app.offset > item1_start);

        // Up scrolls back to item 1's header, then hands off to item 0.
        while app.offset > item1_start {
            key(&mut app, "up");
            assert_eq!(app.cursor, 1);
        }
        assert_eq!(app.offset, item1_start);
        key(&mut app, "k");
        assert_eq!((app.cursor, app.offset), (0, 0));
    }

    #[test]
    fn short_expanded_item_advances_once_fully_visible() {
        let mut app = ready(items(2));
        app.height = 10;
        app.items[0].expanded = true;
        app.items[0].body = Some("short".into());
        app.refresh();
        // Whole expanded item (header + 3 framed lines) fits in viewport.
        key(&mut app, "j");
        assert_eq!((app.cursor, app.offset), (1, 0));
        key(&mut app, "k");
        assert_eq!((app.cursor, app.offset), (0, 0));
    }

    #[test]
    fn page_and_half_page_scroll_update_cursor_when_offscreen() {
        let mut app = ready(items(3));
        app.height = 6;
        app.items[0].expanded = true;
        app.items[0].body = Some(
            (0..20)
                .map(|i| format!("l{i}"))
                .collect::<Vec<_>>()
                .join("\n\n"),
        );
        app.refresh();

        key(&mut app, "ctrl+d");
        assert_eq!((app.cursor, app.offset), (0, 3));
        key(&mut app, "pgdown");
        assert_eq!((app.cursor, app.offset), (0, 9));
        for _ in 0..10 {
            key(&mut app, "pgdown");
        }
        assert_eq!(app.offset, app.max_offset());
        assert_eq!(app.cursor, 0);

        // Add another tall expanded item so paging down moves cursor off item 0.
        app.items[1].expanded = true;
        app.items[1].body = Some(
            (0..10)
                .map(|i| format!("m{i}"))
                .collect::<Vec<_>>()
                .join("\n\n"),
        );
        app.refresh();
        app.cursor = 0;
        app.offset = 0;
        while app.offset < app.item_lines[1] {
            key(&mut app, "pgdown");
        }
        assert!(
            app.cursor >= 1,
            "cursor should follow viewport: {}",
            app.cursor
        );
        key(&mut app, "ctrl+u");
        assert!(app.offset < app.max_offset());
        while app.offset > 0 {
            key(&mut app, "pgup");
        }
        assert_eq!((app.cursor, app.offset), (0, 0));
    }

    #[test]
    fn enter_toggles_and_starts_exactly_one_fetch() {
        let mut app = ready(items(1));
        assert_eq!(key(&mut app, "enter"), [Effect::Fetch(0)]);
        assert!(app.items[0].expanded);
        assert_eq!(app.items[0].loading_stage, Some(Stage::Changelog));
        assert!(key(&mut app, "enter").is_empty());
        assert!(!app.items[0].expanded);
        // Re-expanding while the fetch is in flight doesn't start another.
        assert!(key(&mut app, "enter").is_empty());
    }

    #[test]
    fn rebuild_with_same_upstream_version_prefixes_a_note() {
        let mut app = ready(vec![Item {
            name: "node".into(),
            installed: "26.13.0".into(),
            current: "26.13.0".into(),
            ..Default::default()
        }]);
        assert_eq!(key(&mut app, "enter"), [Effect::Fetch(0)]);
        app.update(Message::Fetched {
            index: 0,
            body: "notes".into(),
            filename: None,
        });
        let body = app.items[0].body.as_deref().unwrap_or_default();
        assert!(body.contains("rebuild"), "{body:?}");
        assert!(body.ends_with("\n\nnotes"), "{body:?}");
    }

    #[test]
    fn fetched_body_is_cached_for_the_session() {
        let mut app = ready(items(1));
        key(&mut app, "enter");
        app.update(Message::Fetched {
            index: 0,
            body: "notes".into(),
            filename: Some("CHANGELOG.md".into()),
        });
        key(&mut app, "enter");
        assert!(key(&mut app, "enter").is_empty());
        assert_eq!(
            app.items[0].changelog_filename.as_deref(),
            Some("CHANGELOG.md")
        );
        assert_eq!(app.items[0].loading_stage, None);
    }

    #[test]
    fn stage_updates_loading_text() {
        let mut app = ready(items(1));
        key(&mut app, "enter");
        app.update(Message::Stage {
            index: 0,
            stage: Stage::File("CHANGELOG.md".into()),
        });
        assert!(line_text(&app).contains("checking CHANGELOG.md..."));
        app.update(Message::Stage {
            index: 0,
            stage: Stage::Releases,
        });
        assert!(line_text(&app).contains("fetching releases..."));
    }

    #[test]
    fn loading_spinner_ticks_then_clears() {
        let mut app = ready(items(1));
        key(&mut app, "enter");
        let before = line_text(&app);
        app.update(Message::Tick);
        assert_ne!(line_text(&app), before);
        app.update(Message::Fetched {
            index: 0,
            body: String::new(),
            filename: None,
        });
        let text = line_text(&app);
        assert!(!text.contains("checking") && text.contains("(empty)"));
    }

    #[test]
    fn out_of_range_results_are_ignored() {
        let mut app = ready(items(1));
        app.update(Message::Fetched {
            index: 5,
            body: "x".into(),
            filename: None,
        });
        app.update(Message::Stage {
            index: 5,
            stage: Stage::Releases,
        });
        app.update(Message::UpgradeDone {
            index: 5,
            error: None,
        });
        assert_eq!(app.items.len(), 1);
        assert!(app.items[0].body.is_none());
    }

    #[test]
    fn a_quits_with_upgrade_all() {
        let mut app = ready(items(2));
        key(&mut app, "a");
        assert_eq!(app.outcome, Some(Outcome::UpgradeAll));
    }

    #[test]
    fn a_while_upgrading_toggles_upgrade_all_after_it() {
        let mut app = ready(items(3));
        assert_eq!(key(&mut app, "u"), [Effect::Upgrade(0)]);
        key(&mut app, "a");
        assert!(app.upgrade_all_after);
        assert_eq!(app.notice.as_deref(), Some(UPGRADE_ALL_QUEUED));
        key(&mut app, "a");
        assert!(!app.upgrade_all_after);
        assert_eq!(app.notice.as_deref(), Some(UPGRADE_ALL_CANCELLED));
        key(&mut app, "a");
        key(&mut app, "j");
        key(&mut app, "u");
        assert_eq!(app.outcome, None);

        let effects = app.update(Message::UpgradeDone {
            index: 0,
            error: None,
        });
        assert!(effects.is_empty(), "the queue is left to upgrade all");
        assert_eq!(app.outcome, Some(Outcome::UpgradeAll));
    }

    #[test]
    fn u_upgrades_in_place() {
        let mut app = ready(items(2));
        app.items[0].upgrade = Upgrade::Failed("old".into());
        assert_eq!(key(&mut app, "u"), [Effect::Upgrade(0)]);
        assert_eq!(app.outcome, None);
        assert_eq!(app.items[0].upgrade, Upgrade::Running);
        assert!(key(&mut app, "u").is_empty(), "already upgrading");
        app.update(Message::UpgradeDone {
            index: 0,
            error: None,
        });
        assert_eq!(app.items[0].upgrade, Upgrade::Done);
        assert!(key(&mut app, "u").is_empty(), "already upgraded");
    }

    #[test]
    fn u_queues_behind_a_running_upgrade_in_press_order() {
        let mut app = ready(items(3));
        assert_eq!(key(&mut app, "u"), [Effect::Upgrade(0)]);
        key(&mut app, "j");
        key(&mut app, "j");
        assert!(key(&mut app, "u").is_empty());
        key(&mut app, "k");
        assert!(key(&mut app, "u").is_empty());
        assert_eq!(app.notice, None);
        assert_eq!(app.items[1].upgrade, Upgrade::Queued);
        assert_eq!(app.items[2].upgrade, Upgrade::Queued);
        assert!(line_text(&app).contains("[queued]"));

        let done = |app: &mut App, index, error| app.update(Message::UpgradeDone { index, error });
        assert_eq!(done(&mut app, 0, None), [Effect::Upgrade(2)]);
        assert_eq!(app.items[2].upgrade, Upgrade::Running);
        assert_eq!(done(&mut app, 2, Some("boom".into())), [Effect::Upgrade(1)]);
        assert!(done(&mut app, 1, None).is_empty());
        assert_eq!(app.items[1].upgrade, Upgrade::Done);
    }

    #[test]
    fn u_on_a_queued_item_unqueues_it() {
        let mut app = ready(items(3));
        key(&mut app, "u");
        key(&mut app, "j");
        key(&mut app, "u");
        key(&mut app, "j");
        key(&mut app, "u");
        key(&mut app, "k");
        assert!(key(&mut app, "u").is_empty());
        assert_eq!(app.items[1].upgrade, Upgrade::Idle);
        let effects = app.update(Message::UpgradeDone {
            index: 0,
            error: None,
        });
        assert_eq!(effects, [Effect::Upgrade(2)]);
        assert_eq!(app.items[1].upgrade, Upgrade::Idle);
    }

    #[test]
    fn upgrade_failure_is_shown_when_expanded() {
        let mut app = ready(items(1));
        key(&mut app, "u");
        app.update(Message::UpgradeDone {
            index: 0,
            error: Some("brew upgrade pkg0: exit 1\nError: boom".into()),
        });
        assert!(matches!(app.items[0].upgrade, Upgrade::Failed(_)));
        assert!(line_text(&app).contains("[upgrade failed]"));
        assert!(!line_text(&app).contains("Error: boom"));
        app.items[0].body = Some("notes".into());
        key(&mut app, "enter");
        let text = line_text(&app);
        assert!(
            text.contains("Upgrade failed:")
                && text.contains("Error: boom")
                && text.contains("notes")
        );
    }

    #[test]
    fn help_opens_and_any_key_closes_it() {
        for k in ["q", "?", "enter", "a"] {
            let mut app = ready(items(2));
            assert!(key(&mut app, "?").is_empty());
            assert_eq!(app.popup, Some(Popup::Help));
            assert!(key(&mut app, k).is_empty());
            assert_eq!(app.popup, None);
            assert_eq!(app.outcome, None);
            assert!(!app.items[0].expanded);
        }
    }

    #[test]
    fn licences_open_from_help_scroll_and_close() {
        for close in ["esc", "q", "?"] {
            let mut app = ready(items(2));
            key(&mut app, "?");
            key(&mut app, "l");
            assert_eq!(app.popup, Some(Popup::Licences(0)));
            key(&mut app, "j");
            key(&mut app, "down");
            key(&mut app, "k");
            assert_eq!(app.popup, Some(Popup::Licences(1)));
            key(&mut app, "pgdown");
            assert_eq!(app.popup, Some(Popup::Licences(9)));
            key(&mut app, "pgup");
            assert_eq!(app.popup, Some(Popup::Licences(1)));
            for _ in 0..view::LICENCES.len() {
                key(&mut app, "space");
            }
            assert_eq!(app.popup, Some(Popup::Licences(view::LICENCES.len() - 8)));
            assert!(key(&mut app, close).is_empty());
            assert_eq!(app.popup, None);
            assert_eq!(app.outcome, None);
        }
    }

    #[test]
    fn notice_lasts_until_next_key() {
        let mut app = ready(items(1));
        app.update(Message::Notice("xdg-open: not found".into()));
        assert_eq!(app.notice.as_deref(), Some("xdg-open: not found"));
        key(&mut app, "down");
        assert_eq!(app.notice, None);
    }

    #[test]
    fn quit_while_upgrading_asks_first() {
        for (first, confirm) in [("q", "y"), ("q", "q"), ("ctrl+c", "ctrl+c")] {
            let mut app = ready(items(2));
            app.items[1].upgrade = Upgrade::Running;
            key(&mut app, first);
            assert_eq!(app.popup, Some(Popup::ConfirmQuit), "{first}");
            assert_eq!(app.outcome, None, "{first}");
            key(&mut app, confirm);
            assert_eq!(app.outcome, Some(Outcome::Quit), "{first} {confirm}");
        }
        for cancel in ["n", "esc", "enter"] {
            let mut app = ready(items(2));
            app.items[1].upgrade = Upgrade::Running;
            key(&mut app, "q");
            key(&mut app, cancel);
            assert_eq!(app.popup, None, "{cancel}");
            assert_eq!(app.outcome, None, "{cancel}");
            assert!(!app.items[0].expanded, "{cancel}");
        }
    }

    #[test]
    fn retried_upgrade_clears_old_failure_from_body() {
        let mut app = ready(items(1));
        app.items[0].body = Some("notes".into());
        key(&mut app, "enter");
        key(&mut app, "u");
        app.update(Message::UpgradeDone {
            index: 0,
            error: Some("Error: boom".into()),
        });
        assert!(line_text(&app).contains("Error: boom"));
        key(&mut app, "u");
        assert!(!line_text(&app).contains("Error: boom"));
    }

    #[test]
    fn quit_keys() {
        for k in ["q", "ctrl+c"] {
            let mut app = ready(items(1));
            key(&mut app, k);
            assert_eq!(app.outcome, Some(Outcome::Quit));
        }
    }

    #[test]
    fn open_effects() {
        let mut app = ready(items(1));
        assert!(key(&mut app, "o").is_empty());
        assert!(key(&mut app, "g").is_empty());
        assert!(key(&mut app, "c").is_empty());
        app.items[0].source = Source::with_forge(GitHub::new("o", "r"));
        assert_eq!(
            key(&mut app, "o"),
            [Effect::Open("https://github.com/o/r".into())]
        );
        assert_eq!(
            key(&mut app, "c"),
            [Effect::Open("https://github.com/o/r/releases".into())]
        );
        app.items[0].changelog_filename = Some("NEWS".into());
        assert_eq!(
            key(&mut app, "c"),
            [Effect::Open("https://github.com/o/r/blob/HEAD/NEWS".into())]
        );
        app.items[0].homepage = "https://home".into();
        assert_eq!(key(&mut app, "o"), [Effect::Open("https://home".into())]);
        app.items[0].source.manual_url = "https://manual".into();
        assert_eq!(key(&mut app, "c"), [Effect::Open("https://manual".into())]);
    }

    #[test]
    fn scroll_to_cursor_both_directions() {
        let mut app = ready(items(20));
        app.height = 5;
        app.line_count = 100;
        app.item_lines = (0..20).map(|i| i * 3).collect();
        app.cursor = 19;
        app.scroll_to_cursor();
        assert_eq!(app.offset, 57 - 5 + 1);
        app.cursor = 0;
        app.scroll_to_cursor();
        assert_eq!(app.offset, 0);
    }

    #[test]
    fn resize_sets_viewport_clamped_to_one() {
        let mut app = App::new(
            items(2),
            Keymap::default(),
            ThemeConfig::default().themes(),
            0,
        );
        app.update(Message::Resize {
            width: 100,
            height: 20,
        });
        assert_eq!((app.width, app.height), (100, 16));
        app.update(Message::Resize {
            width: 100,
            height: 1,
        });
        assert_eq!(app.height, 1);
    }

    #[test]
    fn spinner_ticks_only_while_busy() {
        let mut app = ready(items(1));
        app.update(Message::Tick);
        assert_eq!(app.spinner, 0);
        app.items[0].upgrade = Upgrade::Running;
        app.update(Message::Tick);
        assert_eq!(app.spinner, 1);
    }

    fn manual(url: &str) -> Item {
        Item {
            current: "1.2.3".into(),
            source: Source {
                manual_url: url.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn body_texts() {
        let none = changelog_body(&Item::default(), &Changelog::NoSource);
        assert_eq!(
            none,
            "No repository could be resolved for this package; changelog unavailable."
        );

        let err = Changelog::ManualFailed(anyhow::anyhow!("boom"));
        assert_eq!(
            changelog_body(&manual("https://m"), &err),
            "Could not fetch the configured changelog URL.\n\nboom\n\nKnown changelog: https://m"
        );

        let html = Changelog::ManualHtmlWithoutVersion;
        let body = changelog_body(&manual("https://m"), &html);
        assert!(body.starts_with(
            "The configured changelog is an HTML page that doesn't appear to document 1.2.3."
        ));

        let ok = Changelog::Manual {
            section: "## 1.2.3".into(),
            found: true,
            end: None,
        };
        assert_eq!(
            changelog_body(&manual("https://m"), &ok),
            "(from https://m)\n\n## 1.2.3"
        );

        let file = Changelog::File {
            filename: "NEWS.md".into(),
            section: "x".into(),
            end: None,
        };
        assert_eq!(
            changelog_body(&Item::default(), &file),
            "(from NEWS.md)\n\nx"
        );

        let empty = Changelog::Releases {
            fallback_file: None,
            file_error: None,
            result: Ok(Releases::default()),
        };
        assert_eq!(
            changelog_body(&Item::default(), &empty),
            "No changelog file or GitHub releases found for this package."
        );
        let pre = Item {
            source: Source {
                prereleases_only: true,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            changelog_body(&pre, &empty),
            "No GitHub pre-releases found for this package."
        );
        let undocumented = Changelog::Releases {
            fallback_file: Some("CHANGELOG.md".into()),
            file_error: None,
            result: Ok(Releases::default()),
        };
        assert_eq!(
            changelog_body(&items(1)[0], &undocumented),
            "CHANGELOG.md doesn't document 2.0, and no GitHub release matches it."
        );
        let failed = Changelog::Releases {
            fallback_file: None,
            file_error: None,
            result: Err(anyhow::anyhow!("boom")),
        };
        assert_eq!(
            changelog_body(&pre, &failed),
            "Could not fetch GitHub releases.\n\nboom"
        );
        for (fallback_file, what) in [
            (Some("CHANGELOG.md"), "CHANGELOG.md"),
            (None, "the repository's file listing"),
        ] {
            let unreadable = Changelog::Releases {
                fallback_file: fallback_file.map(String::from),
                file_error: Some(anyhow::anyhow!("boom")),
                result: Ok(Releases::default()),
            };
            assert_eq!(
                changelog_body(&items(1)[0], &unreadable),
                format!("Could not fetch {what}, and no GitHub release matches 2.0.\n\nboom")
            );
        }
    }

    #[test]
    fn release_body_shows_the_whole_found_range() {
        let list = (0..12)
            .map(|i| Release {
                tag_name: format!("v{i}"),
                ..Default::default()
            })
            .chain([Release {
                tag_name: "vX".into(),
                published_at: "2026".into(),
                body: "notes".into(),
                ..Default::default()
            }])
            .collect();
        let changelog = Changelog::Releases {
            fallback_file: None,
            file_error: None,
            result: Ok(Releases { list, found: true }),
        };
        let body = changelog_body(&Item::default(), &changelog);
        assert!(body.starts_with(
            "(from GitHub releases)\n\n### v0 (unknown date)\n\n_no release notes_\n\n"
        ));
        assert_eq!(body.matches("### ").count(), 13);
        assert!(body.contains("### vX (2026)\n\nnotes"));
    }

    #[test]
    fn release_body_says_when_target_is_missing() {
        let item = Item {
            current: "2.0.31".into(),
            ..Default::default()
        };
        let changelog = Changelog::Releases {
            fallback_file: None,
            file_error: None,
            result: Ok(Releases {
                list: vec![Release {
                    tag_name: "v2.0.32".into(),
                    body: "notes".into(),
                    ..Default::default()
                }],
                found: false,
            }),
        };
        assert!(changelog_body(&item, &changelog).starts_with(
            "No GitHub release matches 2.0.31; showing the newest instead.\n\n(from GitHub releases)\n\n### v2.0.32"
        ));
    }

    #[test]
    fn other_forge_links_and_labels() {
        let mut item = Item {
            source: Source::with_forge(GitLab::new("https://gitlab.gnome.org", "GNOME", "glib")),
            ..Default::default()
        };
        assert_eq!(
            item.changelog_url().as_deref(),
            Some("https://gitlab.gnome.org/GNOME/glib/-/releases")
        );
        item.changelog_filename = Some("NEWS".into());
        assert_eq!(
            item.changelog_url().as_deref(),
            Some("https://gitlab.gnome.org/GNOME/glib/-/blob/HEAD/NEWS")
        );
        let changelog = Changelog::Releases {
            fallback_file: None,
            file_error: None,
            result: Ok(Releases {
                list: vec![Release {
                    tag_name: "2.86.0".into(),
                    body: "notes".into(),
                    ..Default::default()
                }],
                found: true,
            }),
        };
        assert!(
            changelog_body(&item, &changelog).starts_with("(from GitLab releases)\n\n"),
            "{}",
            changelog_body(&item, &changelog)
        );
    }

    #[test]
    fn commit_log_body() {
        let item = Item {
            source: Source {
                commit_log: true,
                ..Source::with_forge(GitHub::new("o", "r"))
            },
            ..Default::default()
        };
        let mut commits = Commits {
            list: vec![Commit {
                sha: "ea9eb7edb5eac4a9d175d74523db34fac0fa5180".into(),
                date: "2026-10-30T18:07:02Z".into(),
                subject: "Don't FOLD ldexp.".into(),
            }],
            truncated: false,
        };
        let line = "- Don't FOLD ldexp. ([ea9eb7e](https://github.com/o/r/commit/ea9eb7edb5eac4a9d175d74523db34fac0fa5180), 2026-10-30)\n";
        assert_eq!(
            changelog_body(&item, &Changelog::Commits(Ok(commits.clone()))),
            format!("(from GitHub commits)\n\n{line}")
        );
        commits.truncated = true;
        assert_eq!(
            changelog_body(&item, &Changelog::Commits(Ok(commits))),
            format!(
                "Showing the newest 1 commits; older ones were cut.\n\n(from GitHub commits)\n\n{line}"
            )
        );
        assert_eq!(
            changelog_body(&item, &Changelog::Commits(Ok(Commits::default()))),
            "No commits found between these versions."
        );
        assert_eq!(
            changelog_body(&item, &Changelog::Commits(Err(anyhow::anyhow!("boom")))),
            "Could not fetch GitHub commits.\n\nboom"
        );
    }

    #[test]
    fn release_body_of_only_the_version_counts_as_no_notes() {
        let changelog = Changelog::Releases {
            fallback_file: None,
            file_error: None,
            result: Ok(Releases {
                list: vec![Release {
                    tag_name: "7.1.2-35".into(),
                    body: "7.1.2-35".into(),
                    ..Default::default()
                }],
                found: true,
            }),
        };
        assert_eq!(
            changelog_body(&Item::default(), &changelog),
            "(from GitHub releases)\n\n### 7.1.2-35 (unknown date)\n\n_no release notes_\n\n"
        );
    }

    fn test_kitty_picker() -> Picker {
        let mut picker = Picker::halfblocks();
        picker.set_protocol_type(ratatui_image::picker::ProtocolType::Kitty);
        picker
    }

    fn sample_image() -> DynamicImage {
        DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            40,
            40,
            image::Rgba([255, 0, 0, 255]),
        ))
    }

    #[test]
    fn without_picker_images_stay_clickable_links() {
        let mut app = ready(items(1));
        app.items[0].expanded = true;
        let effects = app.update(Message::Fetched {
            index: 0,
            body: "![shot](https://cdn.example/shot.png)".into(),
            filename: None,
        });
        assert!(effects.is_empty());
        assert!(app.body_images(0).is_empty());
        assert_eq!(app.body_links(0).len(), 1);
        assert_eq!(app.body_links(0)[0].url, "https://cdn.example/shot.png");
    }

    #[test]
    fn with_picker_fetches_and_renders_image_slots() {
        let picker = test_kitty_picker();
        let mut app = ready(items(1)).with_image_picker(Some(picker.clone()));
        app.items[0].expanded = true;
        let effects = app.update(Message::Fetched {
            index: 0,
            body: "![a](https://cdn.example/a.png)\n\n![b](https://cdn.example/b.png)".into(),
            filename: None,
        });
        assert_eq!(
            effects,
            [
                Effect::FetchImage {
                    url: "https://cdn.example/a.png".into(),
                    max_width: 74,
                },
                Effect::FetchImage {
                    url: "https://cdn.example/b.png".into(),
                    max_width: 74,
                },
            ]
        );
        // Re-expanding does not re-queue in-flight images.
        assert!(key(&mut app, "enter").is_empty());
        assert!(key(&mut app, "enter").is_empty());

        let loaded = encode_image(&picker, sample_image(), 74).unwrap();
        app.update(Message::ImageLoaded {
            url: "https://cdn.example/a.png".into(),
            image: Some(loaded),
        });
        app.update(Message::ImageLoaded {
            url: "https://cdn.example/b.png".into(),
            image: None,
        });
        assert_eq!(app.body_images(0).len(), 1);
        assert_eq!(app.body_images(0)[0].url, "https://cdn.example/a.png");
        assert_eq!(app.body_links(0).len(), 1);
        assert_eq!(app.body_links(0)[0].url, "https://cdn.example/b.png");
    }
}
