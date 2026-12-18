# Scripts

这个目录存放 Android/iOS 构建、开发检查、迁移导出与 CI 辅助脚本。

## SillyTavern 迁移导出

在 SillyTavern 根目录的可交互终端运行（Android 可使用 Termux）：

```sh
sh scripts/export-sillytavern-migration.sh
```

脚本生成 TauriTavern 数据迁移扩展可导入的 ZIP。它可以选择是否包含 `data/default-user/backups`，并将 `public/scripts/extensions/third-party` 映射到 `data/extensions/third-party`。

## 构建与发布

- `tauri-app.mjs`：统一调用 Android/iOS Tauri CLI；pnpm、Android Studio 和 Xcode 共用此入口。
- `tauri-before-build.mjs`：构建移动应用使用的前端 bundle。
- `tauri-dev-server.mjs`：按 `tauri.conf.json` 的 `devUrl` 提供开发资源，Rspack 编译成功后通知页面刷新。资源桥契约见 [第三方扩展](../docs/CurrentState/ThirdPartyExtensions.md)。
- `tauri-ios-xcode-script.sh`：补齐 Xcode GUI 构建环境的 PATH，调用 iOS Rust 构建，再运行 `ios-opaque-app-icons.swift` 检查图标外观变体。
- `generate-ios-app-icon-variants.swift`：从 `src-tauri/crates/tauritavern/icons/icon.png` 生成 iOS 的 Any、Dark、Tinted 图标。
- `ios-policy.mjs`：向 iOS 构建注入出厂策略，外测和内测 profile 通过 App Store Connect 导出。
- `ci/verify-release-version.mjs`：校验 Stable tag 与前端、Tauri、Cargo manifest 和 Cargo lock 的版本一致。
- `ci/collect-release-assets.mjs`：验证并归集 Android APK、iOS IPA、TestFlight IPA 和 Web ZIP。
- `ci/distribute-testflight.mjs`：等待 App Store Connect 处理 iOS 构建，写入 What to Test，关联公开外测组并按需提交审核。

## 开发检查

- `check-frontend-guardrails.mjs` 检查前端宿主依赖和文件规模；`guardrails/frontend-lines-baseline.json` 记录规模上限。
- 修改迁移归档结构时，确认它仍符合数据迁移导入器的 `data/...` 契约。
