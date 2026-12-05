mod app;
mod save;
mod theme;

use app::App;
use dioxus::prelude::*;

fn main() {
    launch(App);
}

