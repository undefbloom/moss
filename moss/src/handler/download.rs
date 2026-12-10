pub(crate) struct Download {}

impl mosslib::handler::Download for Download {
    fn on_progress(&mut self, count: u32, total_count: u32, size: u32, total_size: u32) {
        println!(
            "[Download Handler] Count: {count}, Total Count: {total_count}, Size: {size}, Total Size: {total_size}"
        );
    }
}
