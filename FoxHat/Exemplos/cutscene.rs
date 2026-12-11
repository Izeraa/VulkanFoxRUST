// fase1.rs: cutscene com duas personagens e câmera.
// Este arquivo NÃO é compilado pelo Rust: quem lê é o parser da FoxHat (FoxHatParser.rs).
foxhat! {
    scene fase1 {
        set "Scenery/Floresta";

        lighting {
            sun tarde;
            ambient 0.3;
        }

        camera main_camera {
            position (0m, 1.6m, 5m);
            angle (yaw 0deg, pitch -10deg);
            fov 50deg;
        }

        alice = "Characters/Alice" {
            position (0m, 0m, 0m);
            rotation (0deg, 90deg, 0deg);
        }

        bob = "Characters/Bob" {
            position (3m, 0m, -2m);
            hidden;
        }

        time {
            at 0s    alice.play(clip: "idle", loop: true);
            at 1s    alice.moveTo(point: (1.5m, 0m, 0m), duration: 2s);
            at 3s    alice.turn(direction: RIGHT, angle: 90deg, duration: 0.5s);
            at 4s {
                bob.show();
                bob.play(clip: "walk", loop: true);
                bob.walkTo(target: alice, stop_at: 1m);
            }
            at 6s    main_camera.moveTo(point: (0m, 2m, 4m), duration: 2s, ease: inout);
            at 6s    main_camera.zoom(factor: 2, duration: 2s);
        }
    }
}
