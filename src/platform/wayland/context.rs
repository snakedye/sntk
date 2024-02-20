use renderer::FontCache;
use sntk_core::widget::Application;
use vanilla::{
    smithay_client_toolkit::shm::{multi::MultiPool, Shm},
    surface::SurfaceId,
};

use super::WindowAdapter;

/// Wayland context for managing the application's state and resources.
pub struct WaylandContext<T: Application> {
    pub(super) data: T,
    pub(super) fonts: FontCache,
    pub(super) adapter: WindowAdapter<T>,
    pub(super) pool: MultiPool<SurfaceId>,
}

impl<T: Application> WaylandContext<T> {
    pub fn new(shm: &Shm, adapter: WindowAdapter<T>, data: T) -> Self {
        Self {
            data,
            fonts: FontCache::new(),
            adapter,
            pool: MultiPool::new(shm).expect("Failed to create pool!"),
        }
    }
}
