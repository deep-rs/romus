//! Locally favorited albums and playlists.

use std::{collections::HashMap, sync::Arc};

use dtk_gpui::theme::ActiveDtkTheme;
use gpui_kit::{
    AnyElement, Context, EventEmitter, Image, IntoElement, ParentElement, Render, SharedString,
    Styled, Task, Window, div, prelude::*, px,
};

use crate::{
    app::pages::{PageEvent, Services},
    domain::{Page, PlayList},
    i18n::tr,
    runtime::Tokio,
    services::{
        api::{AlbumResponse, ApiError, PlaylistResponse, PlaylistSort},
        library_api, playlists_api,
    },
    ui::{cover, icons::IconName, strings, theme, widgets},
};

pub struct FavoritesPage {
    services: Services,
    albums: Vec<AlbumResponse>,
    playlists: Vec<PlaylistResponse>,
    album_covers: HashMap<String, Arc<Image>>,
    loading: bool,
    loaded: bool,
    error: Option<String>,
    generation: u64,
    task: Option<Task<()>>,
}

impl EventEmitter<PageEvent> for FavoritesPage {}

impl FavoritesPage {
    pub fn new(_cx: &mut Context<Self>, services: Services) -> Self {
        Self {
            services,
            albums: Vec::new(),
            playlists: Vec::new(),
            album_covers: HashMap::new(),
            loading: false,
            loaded: false,
            error: None,
            generation: 0,
            task: None,
        }
    }

    pub fn ensure_loaded(&mut self, cx: &mut Context<Self>) {
        if !self.loaded && !self.loading {
            self.load(cx);
        }
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.generation = self.generation.wrapping_add(1);
        self.loaded = false;
        self.loading = false;
        self.task = None;
        self.albums.clear();
        self.playlists.clear();
        self.album_covers.clear();
        self.error = None;
        self.load(cx);
    }

    pub fn reset(&mut self, cx: &mut Context<Self>) {
        self.generation = self.generation.wrapping_add(1);
        self.albums.clear();
        self.playlists.clear();
        self.album_covers.clear();
        self.loading = false;
        self.loaded = false;
        self.error = None;
        self.task = None;
        cx.notify();
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let Ok(api) = library_api(cx) else {
            self.error = Some(tr("Library unavailable", "曲库不可用").to_owned());
            cx.notify();
            return;
        };
        let Ok(api_for_playlists) = playlists_api(cx) else {
            self.error = Some(tr("Playlists unavailable", "播放列表不可用").to_owned());
            cx.notify();
            return;
        };
        self.loading = true;
        self.error = None;
        cx.notify();
        let generation = self.generation;
        let request = Tokio::spawn(cx, async move {
            let albums = api.favorite_albums().await?;
            let playlists = api_for_playlists.list(PlaylistSort::Custom).await?;
            let mut covers = Vec::new();
            for album in &albums {
                if let Ok(artwork) = api.album_artwork(&album.id, None).await {
                    covers.push((
                        album.id.clone(),
                        artwork.metadata.content_type,
                        artwork.bytes,
                    ));
                }
            }
            Ok::<_, ApiError>((albums, playlists, covers))
        });
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = request.await;
            let Some(this) = this.upgrade() else {
                return;
            };
            this.update(cx, |page, cx| {
                if page.generation != generation {
                    return;
                }
                page.loading = false;
                match result {
                    Ok(Ok((albums, playlists, covers))) => {
                        page.albums = albums;
                        page.playlists = playlists
                            .into_iter()
                            .filter(|playlist| playlist.favorite)
                            .collect();
                        for (id, content_type, bytes) in covers {
                            if let Some(image) = cover::from_bytes(bytes, &content_type, &id) {
                                page.album_covers.insert(id, image);
                            }
                        }
                        page.loaded = true;
                        page.error = None;
                    }
                    Ok(Err(error)) => page.error = Some(error.user_message()),
                    Err(error) => page.error = Some(error.to_string()),
                }
                cx.notify();
            });
        }));
    }

    fn album_card(
        &self,
        index: usize,
        album: &AlbumResponse,
        p: &dtk_gpui::theme::Palette,
    ) -> AnyElement {
        let services = self.services.clone();
        let id = album.id.clone();
        let name: SharedString = album.name.clone().into();
        let artist: SharedString = album.album_artist_name.clone().into();
        let image = self.album_covers.get(&album.id).cloned();
        let hover = theme::hover_background(p);
        div()
            .id(("favorite-album", index))
            .w(px(164.))
            .p(px(6.))
            .rounded(px(8.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .cursor_pointer()
            .hover(move |card| card.bg(hover))
            .on_click(move |_, _, cx| {
                services.navigate(Page::Album(SharedString::from(id.clone())), cx);
            })
            .child(cover::cover(image.as_ref(), 152., 6., p))
            .child(
                div()
                    .w_full()
                    .truncate()
                    .text_size(px(13.))
                    .text_color(theme::text(p))
                    .child(name),
            )
            .child(
                div()
                    .w_full()
                    .truncate()
                    .text_size(px(12.))
                    .text_color(theme::muted(p))
                    .child(artist),
            )
            .into_any_element()
    }

    fn playlist_card(
        &self,
        index: usize,
        playlist: &PlaylistResponse,
        p: &dtk_gpui::theme::Palette,
    ) -> AnyElement {
        let services = self.services.clone();
        let id = playlist.id.clone();
        let name: SharedString = playlist.name.clone().into();
        let count = if crate::i18n::is_simplified_chinese() {
            format!("{} 首歌曲", playlist.track_count)
        } else {
            format!("{} songs", playlist.track_count)
        };
        let hover = theme::hover_background(p);
        div()
            .id(("favorite-playlist", index))
            .w(px(164.))
            .p(px(6.))
            .rounded(px(8.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .cursor_pointer()
            .hover(move |card| card.bg(hover))
            .on_click(move |_, _, cx| {
                services.navigate(
                    Page::PlayLists(PlayList::Custom(SharedString::from(id.clone()))),
                    cx,
                );
            })
            .child(
                div()
                    .size(px(152.))
                    .rounded(px(6.))
                    .bg(theme::overlay(p, 0.08))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(crate::ui::icons::icon(
                        IconName::ListMusic,
                        40.,
                        theme::muted(p),
                    )),
            )
            .child(
                div()
                    .w_full()
                    .truncate()
                    .text_size(px(13.))
                    .text_color(theme::text(p))
                    .child(name),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme::muted(p))
                    .child(count),
            )
            .into_any_element()
    }
}

impl Render for FavoritesPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let album_count = self.albums.len();
        let playlist_count = self.playlists.len();
        let subtitle = if crate::i18n::is_simplified_chinese() {
            format!("{album_count} 张专辑 · {playlist_count} 个播放列表")
        } else {
            format!("{album_count} albums · {playlist_count} playlists")
        };
        let header = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(widgets::page_title(&p, tr("Favorites", "收藏")))
            .child(widgets::page_subtitle(&p, subtitle));

        let album_cards = self
            .albums
            .iter()
            .enumerate()
            .map(|(index, album)| self.album_card(index, album, &p))
            .collect::<Vec<_>>();
        let playlist_cards = self
            .playlists
            .iter()
            .enumerate()
            .map(|(index, playlist)| self.playlist_card(index, playlist, &p))
            .collect::<Vec<_>>();

        let body: AnyElement =
            if self.loading && self.albums.is_empty() && self.playlists.is_empty() {
                div()
                    .py(px(48.))
                    .flex()
                    .justify_center()
                    .text_color(theme::muted(&p))
                    .child(tr("Loading favorites…", "正在加载收藏…"))
                    .into_any_element()
            } else if let Some(error) = &self.error {
                widgets::empty_state(&p, IconName::TriangleAlert, error.clone()).into_any_element()
            } else if self.albums.is_empty() && self.playlists.is_empty() {
                widgets::empty_state(
                    &p,
                    IconName::Star,
                    tr(
                        "Favorite an album or a playlist to find it here",
                        "收藏专辑或播放列表后会显示在这里",
                    ),
                )
                .into_any_element()
            } else {
                let mut column = div().flex().flex_col().gap(px(24.));
                if !album_cards.is_empty() {
                    column = column.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child(widgets::section_title(&p, strings::albums()))
                            .child(div().flex().flex_wrap().gap(px(14.)).children(album_cards)),
                    );
                }
                if !playlist_cards.is_empty() {
                    column = column.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child(widgets::section_title(&p, tr("Playlists", "播放列表")))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(14.))
                                    .children(playlist_cards),
                            ),
                    );
                }
                column.into_any_element()
            };

        div()
            .id("favorites-scroll")
            .size_full()
            .overflow_y_scroll()
            .child(
                div()
                    .w_full()
                    .p(px(theme::PAGE_PAD))
                    .flex()
                    .flex_col()
                    .gap(px(18.))
                    .child(header)
                    .child(body),
            )
            .into_any_element()
    }
}
