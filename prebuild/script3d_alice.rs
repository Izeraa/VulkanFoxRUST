// FoxHat example: Alice scene in the layer/Time form.
// The author writes only FoxHat: no flags, no imports, no Rust main.
// Build reads this .rs as DSL text and FoxHatParser mounts the scene.

layer(5) {
  time(00:00) {
      alice.animation("idle")
  }
  Time (00:05) {
      alice.animation("walk")
      alice.movex(0.5)m
  }
  Time (00:08) {
      alice.animation("jump")
  }
  alice.on("collide") {
      alice.animation("fall")
  }
  alice.on("animation_end") {
      alice.animation("idle")
  }
}

layer(6) {
  Time (00:05) {
      rabbit.run()
  }
}
