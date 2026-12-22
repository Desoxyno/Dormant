mod updater;

use updater::check_updates;

fn main() {
    println!("Dormant Updater v0.1.0");

    check_updates();
}