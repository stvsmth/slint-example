slint::include_modules!();

const LOREM_IPSUM: &str = "\
Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut \
labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris \
nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit \
esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt \
in culpa qui officia deserunt mollit anim id est laborum.\n\n\
Curabitur pretium tincidunt lacus. Nulla gravida orci a odio. Nullam varius, turpis et commodo \
pharetra, est eros bibendum elit, nec luctus magna felis sollicitudin mauris. Integer in mauris eu \
nibh euismod gravida. Duis ac tellus et risus vulputate vehicula. Donec lobortis risus a elit. \
Etiam tempor. Ut ullamcorper, ligula ut dictum pharetra, nisi nunc fringilla magna, in commodo \
elit erat nec turpis. Ut pharetra augue nec augue. Nam elit agna, endrerit sit amet, tincidunt ac, \
viverra sed, nulla.\n\n\
Donec porta diam eu massa. Quisque diam lorem, interdum vitae, dapibus ac, scelerisque vitae, \
pede. Donec eget tellus non erat lacinia fermentum. Donec in velit vel ipsum auctor pulvinar. \
Vestibulum iaculis lacinia est. Proin dictum elementum velit. Fusce euismod consequat ante. Lorem \
ipsum dolor sit amet, consectetuer adipiscing elit. Pellentesque sed dolor. Aliquam congue \
fermentum nisl. Mauris accumsan nulla vel diam.\n\n\
Sed in lacus ut enim adipiscing aliquet. Nulla venenatis. In pede mi, aliquet sit amet, euismod \
in, auctor ut, ligula. Aliquam dapibus tincidunt metus. Praesent justo dolor, lobortis quis, \
lobortis dignissim, pulvinar ac, lorem. Vestibulum sed ante. Donec sagittis euismod purus. Sed ut \
perspiciatis unde omnis iste natus error sit voluptatem accusantium doloremque laudantium, totam \
rem aperiam, eaque ipsa quae ab illo inventore veritatis et quasi architecto beatae vitae dicta \
sunt explicabo.";

fn main() {
    let app = App::new().unwrap();

    let app_weak = app.as_weak();
    app.on_toggle_running(move || {
        let app = app_weak.upgrade().unwrap();
        let is_running = !app.get_running();
        app.set_running(is_running);
        if is_running {
            app.set_content_text(LOREM_IPSUM.into());
        }
    });

    app.run().unwrap();
}
