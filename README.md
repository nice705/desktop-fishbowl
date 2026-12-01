# desktop-fishbowl

Lightweight Windows desktop aquarium: raise a fish you photographed on your own desktop.

**桌面鱼缸。** 轻量化桌面鱼缸，把自己拍的鱼养在桌面上。

**Status: planning.** This repository is not runnable yet. It holds the product plan and the MIT license, and no application code. The detailed plan is [docs/PLAN.md](docs/PLAN.md).

English documentation is below. [中文说明](#中文) follows.

## What this is

desktop-fishbowl (桌面鱼缸) is a transparent, always-on-top aquarium overlay for Windows 10 and 11. Mouse clicks pass through the overlay to whatever is underneath. A tray icon is how you add a fish, pause, and quit.

The fish are yours. You photograph a fish, the app keeps that photo on this computer, and the cutout swims on the desktop. The product is that personal fish, not a pack of generic screensaver art.

## Why this project

Desktop aquariums already exist, and they swim artwork the user did not take. This one is for a fish someone actually keeps, or used to keep: a photograph, cut out, left wandering behind ordinary work. It should stay small, quiet, and on the machine where the photo already lives.

## MVP roadmap

Each step waits until the one before it works.

1. **A prepared cutout.** Import one PNG that already has a transparent background. That fish swims. The overlay is click-through. The tray can add a fish, pause, and quit.
2. **A normal photo.** Remove the background on the device, then offer a simple trim UI so the cutout can be cleaned up.
3. **Several fish.** More than one of the user's fish on screen at once.

Hiding the aquarium during fullscreen games or presentations, and support for more than one monitor, belong to v2. They are outside the first release. macOS comes after Windows. v1 has no mobile app.

## Tech choices

- **Windows 10 and 11 first.** macOS is later. v1 does not target phones or tablets.
- **Rust and Tauri,** so the installer can stay small. The project does not use Electron.
- **2D cutout sprites.** A slight tail and body wave, a horizontal flip when the fish turns, wandering, turning, and avoiding the screen edges. v1 has no 3D.
- **About 30 frames per second,** low CPU when idle, and a lightweight install. Those are requirements of the first version.
- **MIT license.** The copyright line stays the one already in [LICENSE](LICENSE): Copyright (c) 2026 nice705.

Whether a still photograph can be made to look like it is swimming is the main product risk. The plan says to judge that before the project grows past a single fish.

## Privacy

Photos stay on the local machine. The app must not upload them. Do not commit real fish photos, yours or anyone else's, to this repository.

## Contributing

[docs/PLAN.md](docs/PLAN.md) is the source of truth for what v1 is.

Review and discussion of that plan are welcome. Implementation has not started, so there is nothing to build or run. When code arrives, changes should follow the roadmap order above, keep photos local, leave the MIT license in place, and avoid adding personal photographs.

Maintainer: [nice705](https://github.com/nice705).

## 中文

### 这是什么

**桌面鱼缸**（desktop-fishbowl）是跑在 Windows 10 / 11 上的一层透明、置顶的水族箱。鼠标点击会穿透这层窗口，作用到下面的程序。添加鱼、暂停和退出都从托盘图标完成。

鱼是你自己的。拍下一条鱼，照片只留在这台电脑上，抠出来的鱼在桌面上游。这个项目要养的是这条鱼，不是一套通用屏保素材。

### 为什么做

桌面水族箱已经有了，游的通常是用户没有拍过的图。桌面鱼缸想留下一条真正养过的鱼：一张照片，抠出来，在日常工作窗口后面慢慢游。它应该小、安静，并且留在照片已经在的那台机器上。

### MVP 路线

前一步成立，再做下一步。

1. **一张处理好的抠图。** 导入一张已经带透明背景的 PNG。一条鱼在游。覆盖层点击穿透。托盘可以添加鱼、暂停、退出。
2. **一张普通照片。** 在本机去掉背景，再用一个简单的修边界面把抠图收拾干净。
3. **好几条鱼。** 用户自己的多条鱼同时出现在屏幕上。

全屏游戏或演示时自动隐藏，以及多显示器，属于 v2，不在第一版里。先做 Windows，macOS 以后再做。v1 没有移动端。

### 技术选择

- **先做 Windows 10 和 11。** macOS 排在后面。v1 不做手机或平板。
- **Rust + Tauri，** 为了把安装包保持得小。这个项目不用 Electron。
- **2D 抠图精灵。** 轻微的尾巴和身体摆动，转向时水平翻转，在屏幕里游荡、转弯，并避开屏幕边缘。v1 没有 3D。
- **帧率大约 30fps，** 空闲时 CPU 要低，安装包要轻。这些是第一版的要求。
- **MIT 许可证。** 版权行保持 [LICENSE](LICENSE) 里已有的文字：Copyright (c) 2026 nice705。

一张静止照片能不能看起来像在游泳，是最大的产品风险。计划要求在做成多条鱼之前先判断这件事。

### 隐私

照片留在本机。应用不得上传它们。不要把真实的鱼照片（你的或别人的）提交到这个仓库。

### 参与

[docs/PLAN.md](docs/PLAN.md) 是 v1 范围的依据。

欢迎审阅和讨论这份计划。实现还没开始，所以现在没有可以构建或运行的程序。以后有代码时，改动应按上面的路线顺序来，照片保持在本地，MIT 许可证留在仓库里，并且不要加入个人照片。

维护者：[nice705](https://github.com/nice705)。
