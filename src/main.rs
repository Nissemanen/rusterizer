use glfw::{Action, Context, Key, OpenGlProfileHint, WindowEvent, WindowHint, fail_on_errors};

fn main() {
    let mut glfw = glfw::init(fail_on_errors!()).unwrap();

    glfw.window_hint(WindowHint::ContextVersionMajor(3));
    glfw.window_hint(WindowHint::ContextVersionMinor(3));
    glfw.window_hint(WindowHint::OpenGlProfile(OpenGlProfileHint::Core));

    let (mut window, events) = glfw.create_window(300, 300, "Hello Window!", glfw::WindowMode::Windowed).expect("Failed to create window");

    window.make_current();

    unsafe {
        gl::load_with(|s| { 
            window.get_proc_address(s).expect("what") as *const _
        });

        let (width, height) = window.get_framebuffer_size();

        gl::Viewport(0, 0, width, height);
    }


    window.set_key_polling(true);

    while !window.should_close() {
        window.swap_buffers();

        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events) {
            println!("{:?}", event);
            match event {
                WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                    window.set_should_close(true);  
                }
                _=> {}
            }
        }
    }

    println!("hello world!");
}