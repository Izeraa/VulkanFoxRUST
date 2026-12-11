// Jogo estilo Pokémon: andar, porta, NPC, mato.
// Este arquivo NÃO é compilado pelo Rust: quem lê é o parser da FoxHat (FoxHatParser.rs).
foxhat! {
    scene cidade {
        set "Scenery/Cidade";

        camera rpg_camera {
            mode rpg;  focus hero;
            lens ortho;  ortho_height 9m;  pitch -90deg;
        }

        hero = "Characters/Alice" { player;  grid 1m;  position (0m, 0m, 0m); }

        npc_oak = "Characters/Oak" {
            position (2m, 0m, 5m);  solid;
            on interact(hero) {
                npc_oak.lookAt(target: hero);
                rust { /* mostrar diálogo { com chave } */ }
            }
        }

        collider casa_a { shape box; position (6m, 0m, 0m); size (4m, 3m, 4m); }
        collider lago   { shape box; position (-8m, 0m, 2m); size (6m, 1m, 6m); }

        zone porta_casa {
            position (6m, 0m, 2.2m);  size (1m, 2m, 0.4m);
            on enter(hero) { level.goto(scene: "casa", spawn: porta_dentro); }
        }

        spawn de_volta { position (6m, 0m, 3m);  rotation (0deg, 180deg, 0deg); }

        rules {
            hero.walk(directions: FOUR).keys(ARROWS).keys(WASD);
            hero.interact().button(A).key(ENTER);
        }
    }
}
