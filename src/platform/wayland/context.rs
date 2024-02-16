use renderer::{scene::Scene, FontCache};
use scene::alloc::Alloc;
use sntk_core::{shader::Shader, widget::Application};
use vanilla::{
    smithay_client_toolkit::{
        reexports::client::protocol::wl_seat::WlSeat,
        shm::{multi::MultiPool, Shm},
    },
    surface::SurfaceId,
};

use super::WindowAdapter;

/// Wayland context for managing the application's state and resources.
pub struct WaylandContext<T: Application> {
    pub(super) data: T,
    pub(super) fonts: FontCache,
    pub(super) adapter: WindowAdapter<T>,
    pub(super) stylesheet: T::Theme,
    pub(super) pool: MultiPool<SurfaceId>,
}

impl<T: Application> WaylandContext<T>
where
    T::Theme: Default,
{
    pub fn new(shm: &Shm, adapter: WindowAdapter<T>, data: T) -> Self {
        Self {
            data,
            fonts: FontCache::new(),
            adapter,
            stylesheet: Default::default(),
            pool: MultiPool::new(shm).expect("Failed to create pool!"),
        }
    }
}
