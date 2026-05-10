pub mod column;
pub mod preview;

use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Orientation, ScrolledWindow};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use tokio::runtime::Runtime;
use crate::app::State;
use crate::fs::FileEntry;

pub struct MillerState {
    pub columns_box: GtkBox,
    pub columns: Vec<GtkBox>,
    pub watchers: Vec<crate::fs::watcher::DirWatcher>,
}

pub struct MillerWidget {
    pub scroll: ScrolledWindow,
    pub miller_state: Rc<RefCell<MillerState>>,
}

pub fn build_miller(state: State, rt: Arc<Runtime>) -> MillerWidget {
    let scroll = ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Never);

    let columns_box = GtkBox::new(Orientation::Horizontal, 0);
    scroll.set_child(Some(&columns_box));

    let miller_state = Rc::new(RefCell::new(MillerState {
        columns_box: columns_box.clone(),
        columns: Vec::new(),
        watchers: Vec::new(),
    }));

    let initial_path = state.borrow().current_path.clone();
    load_column(miller_state.clone(), state.clone(), rt.clone(), initial_path, 0);

    MillerWidget { scroll, miller_state }
}

pub fn load_column(
    miller_state: Rc<RefCell<MillerState>>,
    app_state: State,
    rt: Arc<Runtime>,
    path: std::path::PathBuf,
    depth: usize,
) {
    let (tx, rx) = async_channel::bounded::<Result<Vec<FileEntry>, String>>(1);

    let path_for_spawn = path.clone();
    let show_hidden = app_state.borrow().show_hidden;
    rt.spawn(async move {
        let result = crate::fs::listing::list_dir(path_for_spawn, show_hidden)
            .await
            .map_err(|e| e.to_string());
        let _ = tx.send(result).await;
    });

    let miller_state_clone = miller_state.clone();
    let app_state_clone = app_state.clone();
    let rt_clone = rt.clone();

    glib::spawn_future_local(async move {
        if let Ok(result) = rx.recv().await {
            // Phase 1: truncate — borrow, mutate, release
            {
                let mut ms = miller_state_clone.borrow_mut();
                ms.watchers.truncate(depth);
                while ms.columns.len() > depth {
                    if let Some(col) = ms.columns.pop() {
                        ms.columns_box.remove(&col);
                    }
                }
            } // borrow_mut released here

            match result {
                Ok(entries) => {
                    // Phase 2: build column — no borrow held
                    let col = column::build_column(
                        entries,
                        app_state_clone.clone(),
                        miller_state_clone.clone(),
                        rt_clone.clone(),
                        depth,
                    );
                    // Phase 3: insert — re-borrow
                    {
                        let mut ms = miller_state_clone.borrow_mut();
                        ms.columns_box.append(&col);
                        ms.columns.push(col);
                    }

                    // Phase 4: start inotify watcher for live refresh
                    let (watch_tx, watch_rx) = async_channel::bounded::<std::path::PathBuf>(16);
                    if let Ok(watcher) = crate::fs::watcher::watch_dir(path.clone(), watch_tx) {
                        let ms2 = miller_state_clone.clone();
                        let state2 = app_state_clone.clone();
                        let rt2 = rt_clone.clone();
                        let watch_path = path.clone();
                        {
                            let mut ms = miller_state_clone.borrow_mut();
                            ms.watchers.push(watcher);
                        }
                        glib::spawn_future_local(async move {
                            if watch_rx.recv().await.is_ok() {
                                // Drain buffered events
                                while watch_rx.try_recv().is_ok() {}
                                // Debounce 200ms
                                glib::timeout_future(std::time::Duration::from_millis(200)).await;
                                // load_column starts a new watcher for subsequent changes
                                load_column(ms2.clone(), state2.clone(), rt2.clone(), watch_path.clone(), depth);
                            }
                        });
                    }
                }
                Err(e) => {
                    tracing::warn!("Failed to list directory: {}", e);
                }
            }
        } else {
            tracing::warn!("Channel closed before directory listing arrived");
        }
    });
}
