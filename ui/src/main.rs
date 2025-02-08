mod app;
mod egui_tools;

use winit::event_loop::{ControlFlow, EventLoop};

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        // pollster is a small executor that lets us "block_on" an async function on desktop targets.
        pollster::block_on(run());
    }
}

async fn run() {
    // 1. Create a new EventLoop (in your code, it's a custom extension of winit's EventLoop).
    let event_loop = EventLoop::new().unwrap();

    // 2. Configure event_loop to poll for events continuously (instead of waiting).
    event_loop.set_control_flow(ControlFlow::Poll);

    // 3. Create an instance of the App struct, which knows how to handle windows, WGPU, and Egui.
    let mut app = app::App::new();

    // 4. Run the app in the event_loop. This will repeatedly call
    //    the methods on our `ApplicationHandler` for each relevant event.
    event_loop.run_app(&mut app).expect("Failed to run app");
}

