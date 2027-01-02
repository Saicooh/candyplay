use super::*;
use crate::player::{arguments, executable, ipc, Options, Session};
use serde_json::json;
use std::{
    env, thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::RECT,
    UI::{
        Input::KeyboardAndMouse::{IsWindowEnabled, VK_ESCAPE, VK_RETURN},
        WindowsAndMessaging::{
            GetClientRect, GetParent, GetWindowLongW, PostMessageW, GWL_STYLE, WHEEL_DELTA,
            WM_KEYDOWN, WM_KEYUP, WM_MOUSEWHEEL, WS_CHILD, WS_VISIBLE,
        },
    },
};

fn wait_for(mut ready: impl FnMut() -> bool, step: &str) {
    let start = Instant::now();
    while !ready() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "Tiempo agotado al {step}"
        );
        thread::sleep(Duration::from_millis(25));
    }
}

fn child_visible(hwnd: isize) -> bool {
    unsafe { GetWindowLongW(hwnd as _, GWL_STYLE) as u32 & WS_VISIBLE != 0 }
}

fn check(w: &WebviewWindow) {
    let video = env::var("CANDYPLAY_TEST_VIDEO").unwrap();
    let session = Session::new(&env::temp_dir()).unwrap();
    let opts: Options = serde_json::from_value(json!({
        "resume": false, "fullscreen": false, "remember": true, "smooth": false,
        "subtitleSize": 50, "subtitleColor": "#ffffff", "subtitleBorder": "#000000",
        "subtitleBack": false, "subtitleStyle": true, "volume": 0, "speed": 1,
        "size":100, "hide":3, "seek":10, "accent":"#ff79a6", "controls":["full"], "keys":{"quit":"q"},
        "audio":"jpn", "subs":"spa", "scale":"off", "thumbs":"off"
    }))
    .unwrap();
    let mut cmd = session
        .command_for(
            &executable().unwrap(),
            &json!({
                "ipc":true,"opts":opts, "title":"Prueba", "label":"E1", "path":video, "smooth":false
            }),
            Some(Path::new(&video)),
        )
        .unwrap();
    arguments(&mut cmd, &opts, false, false);
    cmd.args([
        "--ao=null",
        "--pause",
        "--no-media-controls",
        "--no-input-media-keys",
        "--log-file=run.log",
    ]);
    let parent = w.hwnd().unwrap().0 as isize;
    // Tauri also creates a child window for resizing the borderless frame.
    let library = unsafe {
        FindWindowExW(
            parent as _,
            std::ptr::null_mut(),
            windows_sys::core::w!("WRY_WEBVIEW"),
            std::ptr::null(),
        )
    } as isize;
    assert_ne!(library, 0);
    assert!(child_visible(library));
    let mut ipc = ipc::Channel::attach(&mut cmd).unwrap();
    let mut player = Player::start(w, cmd, Path::new(&video), false).unwrap();
    let log = || {
        String::from_utf8_lossy(&session.bytes("run.log", 1 << 24).unwrap_or_default())
            .lines()
            .filter(|line| line.contains("[e]") || line.contains("[f]"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    wait_for(
        || {
            assert!(
                player.child.try_wait().unwrap().is_none(),
                "mpv terminó: {}",
                log()
            );
            ipc.receive()
                .unwrap()
                .iter()
                .any(|e| matches!(e, ipc::Event::Status(_)))
        },
        "abrir el vídeo",
    );
    let child = video_child(parent, player.child.id()).expect("superficie de vídeo integrada");
    assert_eq!(unsafe { GetParent(child as _) } as isize, parent);
    assert_ne!(
        unsafe { GetWindowLongW(child as _, GWL_STYLE) } as u32 & WS_CHILD,
        0
    );
    assert!(!child_visible(library));
    assert!(child_visible(child));
    // Check input separately because PostMessageW can reach a disabled window.
    player.update().unwrap();
    assert_ne!(unsafe { IsWindowEnabled(child as _) }, 0, "mpv sin entrada");
    unsafe {
        PostMessageW(child as _, WM_MOUSEWHEEL, (WHEEL_DELTA as usize) << 16, 0);
    }
    wait_for(
        || {
            ipc.receive()
                .unwrap()
                .iter()
                .any(|e| matches!(e,ipc::Event::Status(r) if r.volume==5.))
        },
        "subir el volumen con la rueda del ratón",
    );
    for (width, height) in [(960, 540), (880, 600)] {
        w.set_size(PhysicalSize::new(width, height)).unwrap();
        wait_for(
            || {
                let mut rect = RECT::default();
                unsafe {
                    GetClientRect(child as _, &mut rect);
                }
                rect.right == width && rect.bottom == height
            },
            "redimensionar el vídeo",
        );
    }
    // Exercise a real screenshot and the same scene persistence path as the Lua action.
    let db = crate::catalog::memory();
    let id = crate::catalog::upsert(&db, Path::new(&video), None).unwrap();
    for private in [true, false] {
        ipc.send_message(
            json!({"command":["screenshot-to-file","capture.png","video"],"request_id":563}),
        )
        .unwrap();
        wait_for(
            || {
                ipc.receive().unwrap().iter().any(|e|matches!(e,ipc::Event::Room(v) if v["request_id"]==563 && v["error"]=="success"))
            },
            "capturar el fotograma",
        );
        let mark = serde_json::from_value(json!({"target":"scene","at":1.25})).unwrap();
        let result = crate::player::capture::save(&db, id, w, &session, mark, private);
        if private {
            assert!(result.is_err());
        } else {
            assert_eq!(result.unwrap(), "scene");
        }
        assert_eq!(session.size("capture.png"), 0);
    }
    let data: (usize, f64, Vec<u8>) = db
        .query_row(
            "SELECT count(*),at,thumbnail FROM scenes WHERE media=?",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!((data.0, data.1), (1, 1.25));
    let thumb = image::load_from_memory(&data.2).unwrap();
    assert!(thumb.width() <= 320 && thumb.height() <= 200);
    let original = w.inner_size().unwrap();
    for floating in [true, false] {
        player
            .view(View {
                fullscreen: false,
                floating,
                aspect: 16. / 9.,
                action: None,
            })
            .unwrap();
        assert_eq!(w.is_always_on_top().unwrap(), floating);
        assert_eq!(w.inner_size().unwrap() == original, !floating);
    }

    let key = |vk: u16| unsafe {
        PostMessageW(child as _, WM_KEYDOWN, vk as usize, 1);
        PostMessageW(child as _, WM_KEYUP, vk as usize, 0xc0000001);
    };
    for (vk, fullscreen) in [(VK_RETURN, true), (VK_ESCAPE, false)] {
        key(vk);
        wait_for(
            || {
                for event in ipc.receive().unwrap() {
                    if let ipc::Event::Window(view) = event {
                        player.view(view).unwrap();
                    }
                }
                w.is_fullscreen().unwrap() == fullscreen
            },
            "alternar pantalla completa desde Lua",
        );
    }
    assert_eq!(w.inner_size().unwrap(), original);
    key(VK_ESCAPE);
    wait_for(|| player.child.try_wait().unwrap().is_some(), "cerrar mpv");
    assert!(log().is_empty(), "{}", log());
    drop(player);
    wait_for(|| child_visible(library), "restaurar la biblioteca");
    assert_eq!(w.hwnd().unwrap().0 as isize, parent);
}

#[test]
#[ignore = "Requiere WebView2, mpv y un archivo de prueba en CANDYPLAY_TEST_VIDEO"]
fn video_en_la_misma_ventana() {
    let mut context = tauri::generate_context!();
    context.config_mut().app.windows.clear();
    let app = tauri::Builder::default()
        .any_thread()
        .setup(|app| {
            let w = tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::External("about:blank".parse()?),
            )
            .visible(false)
            .focused(false)
            .incognito(true)
            .decorations(false)
            .build()?;
            let handle = app.handle().clone();
            thread::spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check(&w)));
                handle.exit(i32::from(result.is_err()));
            });
            Ok(())
        })
        .build(context)
        .unwrap();
    assert_eq!(app.run_return(|_, _| {}), 0);
}
