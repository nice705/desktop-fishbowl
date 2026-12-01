# desktop-fishbowl plan

中文概要：桌面鱼缸是一个轻量的 Windows 桌面水族箱，用来把自己拍的鱼养在桌面上。v1 只做 Windows 10/11：透明置顶覆盖层、鼠标点击穿透、托盘里添加鱼 / 暂停 / 退出。技术是 Rust + Tauri（不用 Electron），动画是 2D 抠图，带轻微身体和尾巴摆动。照片只留在本机，绝不上传，也不要把真实鱼照片放进仓库。MVP 分三步：透明背景 PNG 的单鱼、本机自动去背景加简单修边、然后多鱼。全屏游戏或演示时隐藏，以及多显示器，是 v2。大约 30fps，空闲 CPU 要低。许可证保持现有 MIT。

The English text below is the plan to review. The paragraph above is a summary for quick reading, not a second specification.

## Summary

desktop-fishbowl (桌面鱼缸) is a lightweight Windows desktop aquarium. A transparent, always-on-top overlay draws fish the user photographed. Clicks pass through to windows underneath. A tray icon adds a fish, pauses the aquarium, and quits.

The differentiator is the user's own fish. Generic screensaver fish are not the product.

Phase 1 is implemented: one transparent PNG, one fish, a click-through overlay, and a tray. It runs on Windows 10 and 11. Milestones 2 and 3 are not built.

## Goals

- Put a fish the user photographed onto the Windows desktop.
- Leave normal computer use intact: the overlay is click-through, and day-to-day control lives in the tray.
- Keep every fish photo on that machine.
- Ship a small installer and a quiet process: about 30fps, low CPU when idle.
- Learn whether a still photo can look like it is swimming before the product grows past one fish.

## Non-goals

These are out of v1.

- macOS, Linux, and any mobile app. macOS may follow after Windows. Mobile is not planned for v1.
- Hiding the overlay during fullscreen games or presentations.
- More than one monitor.
- 3D fish, a general animation studio, or user-authored skeletons.
- Accounts, sync, galleries, sharing, or any upload of photos.
- A library of stock fish as the thing the app is for.
- Background removal, a trim UI, and multiple fish inside the first milestone. Those are milestones 2 and 3.

## Settled decisions

| Topic | Decision |
| --- | --- |
| First platform | Windows 10 and 11 |
| Later platform | macOS, after Windows |
| Mobile | Not in v1 |
| Presence on screen | Transparent, always-on-top overlay |
| Mouse | Clicks pass through to windows underneath |
| Controls | Tray icon: add fish, pause, quit |
| Fullscreen and presentations | v2. The overlay does not auto-hide in v1 |
| Monitors | One monitor in v1. Multi-monitor is v2 |
| Stack | Rust and Tauri. The installer should stay small |
| Electron | Not used |
| Picture | 2D cutout sprite |
| Motion | Slight tail and body wave, horizontal flip when turning, wander, turn, avoid screen edges |
| 3D | Not in v1 |
| Photos | Local machine only. Never uploaded |
| Photos in git | No real user fish photos in this repository |
| Milestone order | (1) transparent PNG, one fish, click-through, tray (2) on-device background removal and a simple trim UI (3) multiple fish |
| Performance | About 30fps cap, low idle CPU, lightweight |
| License | MIT. Keep the existing `LICENSE`. Copyright holder remains the text already in that file: Copyright (c) 2026 nice705 |

## Product behavior

Someone installs a small Windows app. A fish they photographed cruises across the desktop, above other windows, without blocking clicks. They do not drag the fish around as the main interaction. They use the tray when they want to add a fish, pause the motion, or leave.

In the first milestone the fish starts as a PNG that already has a transparent background. In the second, a normal photograph can become that PNG on the same computer, after an automatic matte and a short cleanup. In the third, more than one saved fish can be on screen.

The aquarium is allowed to be ignored. If the wave is pleasant, the fish can sit there for a long time. If a still photo only looks like a sticker sliding sideways, the product has not worked, and later milestones should wait.

## Architecture

v1 is one local process with four parts: the overlay, the tray, the photo pipeline, and the swim behavior. No network service is part of the design.

### Overlay

The aquarium is one borderless window on the primary monitor:

- Transparent, so the desktop and other applications show through.
- Always on top, so the fish stays visible over ordinary windows.
- Click-through, so pointer input reaches the window underneath. The overlay is not a click target.
- Covers the primary monitor in v1. Whether that rectangle includes the taskbar or stops at the work area is open; see [Open questions](#open-questions). Multi-monitor placement is v2.

On Windows this is the usual layered, transparent, topmost window that does not hit-test the pointer (`WS_EX_LAYERED`, `WS_EX_TRANSPARENT`, `WS_EX_TOPMOST`), or the Tauri equivalent. The exact call is an implementation choice. The behavior above is the requirement.

The window should follow the monitor's DPI so the cutout stays inside the overlay and does not turn into a blur of the source photo. It should not steal keyboard focus during normal swimming.

The trim UI in milestone 2 cannot live on this click-through window, because the user has to point at it. That UI is a separate, ordinary window. The system file dialog used by "Add fish" is also an ordinary window and can take clicks while the overlay stays click-through.

### Tray

A tray icon exists for as long as the process runs. v1 menu:

- **Add fish.** Milestone 1 opens a file picker for a PNG with a transparent background. Milestone 2 can also start from a normal photo and then open the trim UI. Milestone 3 adds another fish instead of being limited to one.
- **Pause.** Stops the swim loop so the process goes quiet. The same command resumes it.
- **Quit.** Closes the overlay and exits.

Pause and quit have to work even though the overlay ignores the mouse. The tray is the control surface on purpose.

### Photo pipeline

Fish files live in the operating system's per-user application data directory (the Tauri app data path or the same idea), outside this git repository. They are normal image files the user could delete by uninstalling or by removing that folder. They are not committed, and they are not sent anywhere.

Milestone 1:

1. The user picks a PNG.
2. The app checks that it can be decoded and that it has a transparent background worth swimming (a real alpha channel, non-empty visible pixels).
3. The app copies it into local app data and uses it as the single sprite.

Milestone 2, still entirely on device:

1. The user picks a normal photo (a JPEG or PNG without a useful alpha mask).
2. An on-device background removal step produces a matte.
3. A simple trim UI lets the user clean that matte: erase leftover background, restore fish that the matte cut off, and tighten the bounds around the fish.
4. Confirming writes a local PNG with transparency and replaces the swimming sprite. Cancelling leaves the previous fish in place.

"Simple" is the bound on that UI. It is a cutout cleanup, not a paint program, not layers, and not a general editor.

Milestone 3 stores more than one accepted cutout and can show them together. Each fish still comes from the same local pipeline.

No milestone may add an upload, an account, or a request that sends image bytes off the machine. Telemetry that includes photo contents is out as well.

### Swim behavior

The sprite is the cutout. Motion in v1:

- **Wander.** The fish cruises across the overlay, with occasional changes of direction, so the path is not a single back-and-forth loop.
- **Turn.** Direction changes are visible turns, not instant slides.
- **Flip.** When the horizontal facing changes, the sprite flips horizontally. The source photo is assumed to be a side view; a front-on photo will look weaker, and that is an accepted limit of v1 rather than a 3D head turn.
- **Avoid screen edges.** The fish turns or steers before it leaves the overlay. It should not pile up halfway off the screen.
- **A slight tail and body wave.** Enough deformation that the cutout does not read as a rigid sticker. The wave is visual. It does not define collision or the wander path.

One fish uses this behavior in milestones 1 and 2. Milestone 3 runs the same behavior per fish. Fish do not need to school, avoid each other, or react to the cursor in v1. Those would be later ideas, not part of "multiple fish."

The render loop is capped at about 30 frames per second. Pause stops animation ticks instead of busy-waiting. Idle CPU should stay low when the fish is paused and should stay modest while one fish swims.

How the wave is produced (a mesh warp, a few soft regions, a shader displacement, or a short generated frame cycle) is deliberately open. The requirement is the look and the CPU cost, not a named technique. See [Risks](#risks).

### Process and packaging

- One desktop process, started by the user. Launch at Windows sign-in is not a v1 requirement.
- Tauri packages a Rust host and its window. The renderer inside that window (a small web view, or a Rust drawing surface) is an open implementation choice. Whichever it is, it still has to meet the installer size, the 30fps cap, and the idle-CPU goal.
- The Windows installer should stay small. That is why the stack is Rust and Tauri, and why Electron is not used. A background-removal model in milestone 2 has to be judged against that size goal.
- Distribution details (MSI or NSIS, code signing) are open. They do not change the product behavior above.

## MVP phases

Build them in order. Do not start a later phase by skipping the acceptance of the earlier one.

### Phase 1 — one transparent PNG

Acceptance:

- Runs on Windows 10 and Windows 11.
- Shows one fish from a user-chosen PNG with a transparent background.
- The overlay is transparent, always on top, and click-through on the primary monitor.
- The tray can add a fish, pause and resume, and quit.
- The fish wanders, turns, flips when it changes horizontal facing, avoids the overlay edges, and has a slight tail and body wave.
- The frame rate is capped at about 30fps. Pausing drops the animation work.
- The PNG is stored only in local app data. Nothing is uploaded.
- No second fish, no background removal, no fullscreen detection, no multi-monitor layout.

This phase is also the test of the product risk. Spend time looking at one good side-view cutout for a long session. If it still looks like a sticker, improve the wave or narrow the photo guidance before building phase 2.

### Phase 2 — a normal photo, on device

Acceptance, in addition to phase 1:

- The user can start from an ordinary photo, not only from a pre-cut PNG.
- Background removal runs on the device. The original and the matte stay local.
- A simple trim UI can erase leftovers, restore missing parts of the fish, and tighten the bounds.
- The accepted result is a local transparent PNG and becomes the one swimming fish.
- Cancelling the trim does not destroy the fish that was already swimming.
- Installer size and idle CPU are still in the lightweight range after the removal code is included.

### Phase 3 — multiple fish

Acceptance, in addition to phase 2:

- The user can keep more than one local cutout and show them at the same time.
- Each fish swims with the phase 1 behavior.
- Adding a fish does not require an account or a network call.
- The 30fps cap and the low idle cost still hold for a small handful of fish. The plan does not promise a large school. If CPU climbs too fast, cap the count rather than dropping the performance goal.

## Version 2

Explicitly deferred:

- Hide the overlay when a fullscreen game or presentation is in front, and show it again when that ends. v1 may be covered by a fullscreen application. That is a known gap, not a bug to squeeze into phase 1.
- Draw on each connected monitor, with a sensible choice of which displays are enabled.

macOS is a later port of the same behavior, not a v1 deliverable and not automatically part of v2. Mobile stays out.

## Performance

- Cap rendering around 30fps. Extra frames are not a goal.
- Pause must idle. A paused aquarium should not keep a hot render loop.
- One swimming fish should be cheap on a normal Windows 10/11 desktop. The app is a background decoration, not a game the user is playing.
- Prefer a small installer over extra runtime features. New dependencies, especially in phase 2, have to justify their size.

## Privacy

- Fish photos and generated cutouts stay on the local machine.
- The application must not upload them, attach them to a request, or copy them into this repository.
- Do not add real user fish photos as samples, fixtures, screenshots, or test data. A future test can use a synthetic image drawn for the purpose, and even that should wait until there is code to test.
- The app data directory is outside the git work tree. The root `.gitignore` ignores a few drop-folder names in case a photo is saved into a working copy by mistake. Ignoring those names is a backstop, not the storage design.

## Risks

1. **A still photo does not look alive.** This is the main product risk. One side-view photo has no separate tail layer, no swim cycle, and often no clean silhouette. A weak wave will be obvious within a minute on the desktop. Phase 1 exists to face that before background removal and multiple fish add scope.
2. **Hard photographs.** Three-quarter angles, bent bodies, motion blur, tank glass, reflections, and cluttered backgrounds will hurt both the wave and, in phase 2, the matte. v1 can ask for a clear side view and still fail on some real photos. The trim UI is there because automatic removal will be wrong sometimes.
3. **Click-through and topmost windows on Windows.** DPI, full-screen borderless games (v2), elevated windows, and some security desktop surfaces can fight a layered topmost window. Phase 1 has to prove the common case: a normal desktop, ordinary apps underneath, clicks still landing on those apps.
4. **Phase 2 weight.** An on-device matting model can wreck the "small installer" reason for choosing Tauri. If a model is large or heavy, the milestone needs a smaller model or a narrower promise, not a silent stack change to Electron.
5. **Renderer cost.** A webview that repaints a full transparent window every frame can miss the idle-CPU goal even at 30fps. The open choice of renderer should be made with a measurement, not only with familiarity.
6. **Unsigned Windows install.** SmartScreen warnings can make a small personal app look untrustworthy. Signing is unsolved and is not required to write the plan. It will matter on the first public installer.

## Open questions

These were unset on purpose when the plan was written. Phase 1 code uses working defaults for questions 1, 4, 5, 6, 7, and 9: a Tauri webview canvas, Simplified Chinese tray labels, replacing the current fish, the primary-monitor work area (not the taskbar), pause leaving the fish where it is, and a single instance. The README records them. Edit this plan before changing those choices in code.

1. **Renderer.** A canvas in the Tauri webview, or a Rust renderer in the window? Decide with phase 1 prototypes against installer size, transparency, and idle CPU.
2. **Wave technique.** Mesh warp, a few soft body regions, shader displacement, or baked frames? The phase 1 look test picks this. Quality of that motion matters more than which method wins.
3. **Background removal.** Which on-device method, and what size is still acceptable in the installer? Decide at the start of phase 2, after phase 1 has earned it.
4. **UI language.** Simplified Chinese, English, or both? The product name and the maintainer's primary environment are Chinese; the repository is also written in English for GitHub. The interface language can follow later and is not blocking the plan.
5. **Add fish while one fish already exists, in phases 1 and 2.** Replacing the current fish is the smaller behavior. Keeping a rejected extra file would invent a library before phase 3. Replacement is the suggested phase 1 behavior, and it is still open.
6. **Overlay rectangle.** The monitor work area (excluding the taskbar) is the suggested default. Covering the taskbar is the alternative.
7. **Pause appearance.** Suggested default: leave the fish where it is and stop moving it. Hiding the fish on pause is a different command and is easy to confuse with the v2 fullscreen hide.
8. **How many fish in phase 3.** "Multiple" needs a practical cap once CPU is measured. The cap is a phase 3 measurement, not a number to invent now.
9. **Single instance.** Two processes would stack two overlays. A single-instance check is likely worth having, and it was not part of the agreed v1 list.
10. **Autostart, signing, and installer format.** Not required for v1 behavior. Decide when there is something to install.

## Repository rules

- Phase 1 application source is in this repository. Later milestones still wait until the earlier acceptance holds. The MIT license stays as it is.
- Keep `LICENSE` as it is, including `Copyright (c) 2026 nice705`.
- Do not add personal fish photos, placeholder screenshots, or fake sample photographs.
- Contributions should follow the milestone order and the settled decisions table. Change a settled decision in the plan first, in a reviewed edit, rather than drifting away from it in code.
