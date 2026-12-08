use crate::handler::Adapter;

pub trait Download {
    fn on_progress(&mut self, count: u32, total_count: u32, size: u32, total_size: u32);
}

impl<T: Download + ?Sized> portablemc::download::Handler for Adapter<'_, T> {
    fn on_progress(&mut self, count: u32, total_count: u32, size: u32, total_size: u32) {
        self.0.on_progress(count, total_count, size, total_size);
    }
}
