mod app;
mod save;

use app::App;
use dioxus::prelude::*;

fn main() {
    launch(App);
}

