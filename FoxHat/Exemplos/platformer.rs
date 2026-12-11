// Jogo estilo Mario World: gravidade, salto e plataformas.
// Este arquivo NÃO é compilado pelo Rust: quem lê é o parser da FoxHat (FoxHatParser.rs).
foxhat! {
    scene fase_1_1 {
        set "Scenery/Fase11";
        gravity 25m/s2;

        camera platformer_camera {
            mode platformer;  focus hero;
            lens ortho;  ortho_height 10m;
            look_ahead 2m;  follow_y ground;
            smoothing 0.15s;  deadzone (1m, 0.5m);
            bounds ((-20m, -5m), (200m, 15m));
        }

        hero = "Characters/Mario" {
            player;  gravity;  lock z;
            position (0m, 0m, 0m);
        }

        collider chao  { shape box; position (50m, -1m, 0m); size (120m, 2m, 4m); }
        collider nuvem { shape box; position (12m, 4m, 0m); size (4m, 0.4m, 4m); one_way; }

        rules {
            hero.walk().joystick(STICK).keys(ARROWS);
            hero.jump(height: 2.5m).key(SPACE).button(A);
        }
    }
}
