mod app;
mod save;
mod save_queue;

use app::App;
use dioxus::prelude::*;

fn main() {
    launch(App);
}

