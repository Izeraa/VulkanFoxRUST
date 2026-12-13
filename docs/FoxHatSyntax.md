# FoxHat Syntax

FoxHat is the 3D DSL, sibling of WolfStorm. Layers organize
the interface and the scene, Time says when things happen, and
the same code moves several characters at once, each in its
own layer. Filebox organizes the subjects/objects; Anderson
does not intend to model 3D — characters walk and animate,
perhaps with downloaded animations.

## The form

    layer 5 {
      Time (00:00) {
          alice.animation("idle")
      }
      Time (00:05) {
          alice.animation("walk")
          alice.movex(0.5)m
      }
      Time (00:08) {
          alice.animation("jump")
      }
    }

    layer 6 {
      Time (00:05) {
          rabbit.run()
      }
    }

- layer N { ... } — a layer of the scene (3D layers are
  1-150; 3DMAX uses 1-200).
- Time (mm:ss) { ... } — when the commands inside happen.
- subject.command(...) — the subject, a dot, what happens.
  Learn one command, learn them all.

## Commands

- alice.animation("walk") — change the subject animation.
  Filebox knows where the animation lives; the machine finds
  the file, blends the transition and plays it at the right
  time. Simple and practical: one command, no manual.
- alice.movex(0.5)m — move the subject 0.5 meters in x.
  The unit is written with the number.

## Principles

Same as WolfStorm: syntax is very important, names in
English, struct blocks, simple to write and classic to
compile, complexity optional, low level always possible.
3D programs work with glib and Rust in layers; worlds/
(phases, scenarios) and assets/ (meshes, bitmaps) are
created by the build.
