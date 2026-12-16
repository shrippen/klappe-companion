#pragma once

class QObject;

// The internal demo (ARCHITECTURE.md, "Building blocks"): the landing-page screenshots of the
// shared demo world, taken by running the steps of demo/shots.json on the window. Built only with
// -DCOMPANION_DEMO=ON, never shipped; demo/start.sh runs it, and crates/demo has written the data
// before.
//
//   demo/start.sh ──▶ crates/demo writes the data ──▶ the app with the window
//                                                        │
//                                                        └─ Demo::shoot()  with SHOT_PLAN and
//                                                           SHOT_DIR: each shot's steps,
//                                                           <name>.png, quit
namespace Demo {

// After the window opened: the shots of SHOT_PLAN into SHOT_DIR, then the app quits.
// Without a plan nothing happens (the demo to look at).
void shoot(QObject *window);

} // namespace Demo
