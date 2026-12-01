use std::print;

use winit::{application::ApplicationHandler, event_loop::EventLoop, window::Window};

struct App {
    window: Option<Window>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        print!("Resume called");
        let window_attributes = Window::default_attributes().with_title("Web GPU Rendered window");
        self.window = Some(event_loop.create_window(window_attributes).unwrap());
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
    }
}

fn main() {
    println!("Hello, world!");
    let mut app = App { window: None };
    let event_loop: EventLoop<()> = EventLoop::new().unwrap();
    event_loop
        .run_app(&mut app)
        .expect("Failed to initialize the app");
    println!("APP CREATED");
}
