use renderer::{scene::Scene, FontCache};
use scene::alloc::Alloc;
use sntk_core::{shader::Shader, widget::Application};
use vanilla::{
    smithay_client_toolkit::{
        reexports::client::protocol::wl_seat::WlSeat,
        shm::{multi::MultiPool, Shm},
    },
    surface::SurfaceId,
    DisplayState, Visit,
};

use super::WindowAdapter;

/// Wayland context for managing the application's state and resources.
pub struct WaylandContext<T: Application> {
    pub(super) data: T,
    pub(super) fonts: FontCache,
    pub(super) adapter: WindowAdapter<T>,
    pub(super) scene: Scene<Shader>,
    pub(super) stylesheet: T::StyleSheet,
    pub(super) pool: MultiPool<SurfaceId>,
    pub(super) seat: Option<WlSeat>,
}

impl<T: Application, W> Visit<&'_ DisplayState<W>> for WaylandContext<T> {
    fn visit(&mut self, display: &'_ DisplayState<W>) {
        self.seat = display.seat.seats().next();
    }
}

impl<T: Application> WaylandContext<T>
where
    T::StyleSheet: Default,
{
    pub fn new(shm: &Shm, adapter: WindowAdapter<T>, data: T) -> Self {
        let alloc = Alloc::new();
        let mut scene = Scene::new(alloc);
        scene
            .builder()
            .insert(scene::rect::Rect::default(), Shader::Clear); // We put a simple root shader so there's damage on the first frame.
        Self {
            data,
            fonts: FontCache::new(),
            adapter,
            scene,
            seat: None,
            stylesheet: Default::default(),
            pool: MultiPool::new(shm).expect("Failed to create pool!"),
        }
    }
}
