# AI Handoff

更早的紀錄（2026-10-31 以前）已原文移至 `docs/ai-handoff-history-2026-10-31-and-earlier.md`。

## 目前限制（2026-12-23，優先於 `AGENTS.md` 較早的遊戲內授權）
- **使用者指示「不要開啟遊戲驗收」**：不得啟動遊戲或做遊戲內驗收。遠端桌面由使用者本人使用，代理不得操作桌面或視窗。解除須由使用者明確告知。
- 安裝版 `MAPS\ENDL_005` 仍是劇情地圖；原檔備份 `%TEMP%\arm-ENDL_005-backup-20261115` **不可刪除**。清理 `%TEMP%\arm*` 時務必排除它。
- 原生群組就地變更隊伍／旋轉、水位 255 上限，都需要遊戲證據，暫不更動。

## 2026-12-23 Claude Code：雲端接手，處理 CI 失敗與有限的程式缺口
- Windows PC 基準（`d3a8d90`，MSVC）：`cargo test --workspace --locked --no-fail-fast` 290 組、2890 passed、0 failed、25 ignored。**MSVC `link.exe` 已恢復，不再需要 `rust-lld`／`LIB` 暫行作法**，下方舊紀錄的相關描述已過時。
- 「Rust rewrite」CI 長期失敗的原因：`storage::tests::guard_checks_components` 斷言真實的 `C:\Program Files (x86)\Against Rome\MAPS\ENDL_005` 可寫，只有裝了遊戲且有標記檔的機器才成立。防護邏輯正確、未更動；改由合成安裝目錄（含 `Program Files (x86)`）驗證標記檔規則。
- `scenario_ui.rs`：復原／重做後選取跟隨同一事件（事件沒有 ID，以內容比對；被改掉或移除時維持索引）。瀏覽器搜尋與編輯器下拉選單改用同一份目標名稱，貼上完整的「別名 / ID」可找到事件；原本找不到。條件種類不支援時會列出診斷。
- `design_check_ui.rs`：劇本驗證失敗時逐事件補列其他錯誤（`scenario-event-invalid`）；只有確認已涵蓋的原始錯誤才省略，不再互相遮蔽。
- `packaging_ui.rs`：匯出目的地拒絕原因隨介面語言顯示；新增讀回驗證失敗分支的測試。
- `spawn_placement_ui.rs`：原生群組拒絕訊息雙語化，並提示先複製再改副本；測試確認依提示操作可行。
- `textures_ui.rs`：測試用 ZIP 簽章的控制位元組改為 `\x` 跳脫（位元組相同），Git 不再視為二進位檔。
- 測試暫存資料夾：`tests/support/temp_unique.rs` 改為測試執行緒結束時自動刪除（panic 也會），並改用於實測會殘留的測試。PC 上既有的殘留資料夾未清理。
- 驗證（雲端 Linux，以 `x86_64-pc-windows-gnu` 目標在 wine 執行，屬輔助證據）：新測試在還原舊邏輯時失敗、修正後通過。整個工作區跑過一次：未通過者除環境差異外無其他（wine 不支援 junction、`cmd` 相關指令與絕對路徑判定；非 CRLF 簽出造成的固定檔比對；`feature_detection_complete_regressions` 在 wine 中卡住，未修改的 `d3a8d90` 也相同）。之後測試清理的修改只重跑受影響套件，暫存資料夾無殘留。
- 正式 Windows／MSVC 結果（PR #11，提交 `dbab54c`，「Rust rewrite」run 51364860452）：全部步驟成功，包含先前一直被跳過的桌面建置、可攜套件發布、套件契約與解壓後冒煙測試；記錄合計 294 組、2977 passed、0 failed、25 ignored（部分 trace 測試在兩個步驟各計一次）。上述 wine 環境的失敗在 Windows 上均未出現。
- **未驗證**：桌面視窗實際操作與任何遊戲內行為。

## 2026-11-15 Codex：環境來源與任務快速修正稽核
- 環境面板載入後，外部更動 `boden.ini`、`soundscape.sndz` 或簡報，後續面板儲存可能覆寫較新的內容；已加入來源快照與交易前檢查，定向衝突及失敗重試測試通過。完整 lib 初次 2 項失敗：一項為快速修正復原步數預期，另一項交易回滾夾具在載入後新增簡報；調整測試後整合驗證通過。
- 設計檢查「補齊勝敗」快速修正先後新增兩事件，255 事件時重現第二步失敗卻保留第一步；現整批驗證並單步復原，專項測試、`design_check_ui::tests` 36 項及 `scenario_ui::tests` 74 項通過。
- 子代理重現載入時無 `emboss.bmp`、外部新增後修改高度仍成功存檔並保留未重算浮雕；已增加缺檔來源驗證，`cargo test -p against-rome-editor-app --locked --test emboss_external_probe -- --nocapture` 2 passed，確認拒絕、保留資料及移除外部檔後重試；`safe_save_` 53 passed。未做遊戲實測。
- 整合驗證：獨立 `%TEMP%\arm-codex-20261115` target 與 `rust-lld`，依序 `cargo check --workspace --locked`、`cargo test --workspace --locked --no-fail-fast -- --quiet`、`cargo build --workspace --locked` 均 exit 0；編輯器 lib 1053 passed、6 ignored；`--smoke-test` 完成三次 UI 更新，`git diff --check` 通過。交易最後檢查至實際替換間仍可能有外部寫入競態；MSVC `link.exe` 仍不可用。
- `quser` 仍為 `Disc`；桌面及遊戲內驗收未完成，未更動安裝版遊戲。

## 2026-11-15 Codex：存檔與劇本交錯編輯衝突稽核
- 事件節點圖開啟後清單變更，套用舊圖可能覆蓋後續事件；已加入來源快照及衝突拒絕，`cargo test -p against-rome-editor-app --locked --lib scenario_ui::tests -- --quiet` 74 passed。新增測試初次因遊戲文字不支援中文被 Windows-1251 驗證拒絕，改用英文後通過。
- 地形載入後遭外部修改，Safe Save 會以舊記憶體內容覆寫；子代理以附加 `boden.bmp` 尾端位元組重現，原流程仍回報成功。已加入來源位元組及提交前驗證，`safe_save_` 定向 52 passed、提交失敗後重試 1 passed；驗證後至實際替換期間仍有外部寫入競態。
- 驗收勾選在建立空白地圖、同圖外部修改後重載或改圖後存檔可能過期；已改為成功載入／建立空白時重設，成功儲存實際變更後重設，失敗或無變更保留，未儲存時明示舊驗收不適用。`cargo test -p against-rome-editor-app --locked --lib acceptance_checklist -- --nocapture` 3 passed；尚不會偵測未重載的外部修改。
- 整合驗證：獨立 `%TEMP%\arm-codex-20261115` target 與 `rust-lld`，依序 `cargo check --workspace --locked`、`cargo test --workspace --locked --no-fail-fast -- --quiet`、`cargo build --workspace --locked` 均 exit 0；編輯器 lib 1049 passed、6 ignored；新執行檔 `--smoke-test` 完成三次 UI 更新，`git diff --check` 通過。既有測試未使用變數／匯入警告仍在；未做桌面操作或遊戲內驗收。
- `quser` 仍為 `Disc`，無法進行桌面及遊戲內驗收；未更動安裝版遊戲。

## 2026-11-15 Codex：接續地圖編輯器與備份文件安全
- `quser` 再次顯示工作階段 `Disc`，桌面與遊戲內驗收仍未完成。唯讀稽核發現故事地圖文件的備份與還原路徑不一致，且範例先刪除目標；已改為明確辨識備份、拒絕覆寫既有備份並移除整目錄刪除指令。尚未執行安裝或還原，未更動遊戲檔案。
- 子代理修正驗收勾選跨地圖沿用：同圖重載與載入失敗保留，成功切換地圖清除；定向測試 1 passed。設計檢查依劇本編譯器語意只檢查啟用事件的外交隊伍，並計入啟用事件的生成動作；定向 `team_` 測試 18 passed。初次測試因新測試誤用 `MapIssue` 方法編譯失敗，修正後重跑通過。
- 驗證：獨立 `%TEMP%\arm-codex-20261115` target、`rust-lld` 與 Windows SDK 函式庫環境，依序執行 `cargo check --workspace --locked`、`cargo test --workspace --locked --no-fail-fast`、`cargo build --workspace --locked` 均成功；編輯器 lib 測試 1042 passed、6 ignored。新建執行檔 `--smoke-test` 成功執行三次 UI 更新，`git diff --check` 通過。MSVC 的 `link.exe` 仍缺失；未驗證桌面操作、遊戲內事件或故事地圖實際可玩性。

## 2026-11-15 Claude：劇情地圖遊戲內試跑再次受阻——桌面工作階段已中斷且鎖定（非地圖問題）
- 乾淨重試（只啟動一次、不點任何東西）：computer-use 截圖回報 `desktopCapturer returned no screen sources`，遊戲未執行時也一樣；`quser` 顯示工作階段 `STATE=Disc`，`LogonUI` 執行中（鎖定畫面）。
- `Against_Rome.exe` 直接啟動後約 20 秒以 ExitCode 0 結束、10 秒時 `Responding=False`、無當機傾印、無 Application 事件。A/B 對照：把 `ENDL_005` 暫時換回原備份再啟動，同樣 20 秒結束 → **與劇情地圖無關**，是沒有可用顯示時遊戲無法建立畫面。（同日稍早桌面未鎖定時，同一程序可存活數分鐘。）
- 對照後已重新安裝劇情地圖：安裝版 `MAPS\ENDL_005` 與 `re_workspace\story-map-the-last-granary\ENDL_005` 56/56 SHA-256 相符。原備份仍在 `%TEMP%\arm-ENDL_005-backup-20261115`。
- 結論：遊戲內驗收需要有人在已解鎖的本機桌面上操作；代理在目前環境無法完成。

## 2026-11-15 Claude（派工）＋ Agy：可遊玩劇情地圖〈The Last Granary〉已製作並安裝到 ENDL_005；視窗化包裝診斷
- 使用者要求「真的做出一個可以玩的劇情地圖」並指示都交給子代理。Agy 以編輯器公開 API 寫出 `apps/against-rome-editor/tests/story_map_builder.rs`（`#[ignore]`，`AR_STORY_MAP_DIR`，拒絕含 `program files` 的路徑），在 `%TEMP%\arm_story_20261115\Against Rome`（SYSTEM 與 ENDL_005 副本）建置並 Safe Save。為此把 `EditorApp::design_check`、`effective_map_settings`、`ScenarioUi::replace_events`／`add_objective`／`add_skirmish_hostile_preset` 改為 `pub`。
- 劇本（7 事件，取代 ENDL_005 原有 6 個測試事件）：0:00 簡報＋隊伍 0/1 敵對；1:00／3:00／5:00 三波匈人（`HUN_KAVINF00` 5／6／8、`HUN_KAVSCH00` 0／3／5）自 `(1280,1280)` 進攻主屋 `(10624,10112)`；`GER_INF01` 進入 `(7680,7680)..=(8192,8192)` 的偵察提示；8:00 勝利；主屋 `GER_HAU00` 被毀則失敗。事件表與安裝／還原步驟見 `docs/story-map-the-last-granary.md`。
- Claude 親自核對：`arm_scenario.json` 7 事件；與原檔相比只有 `arm_scenario.json`、`SCRIPT\ak_level.bci`（28,804→141,666 位元組）變更與新增 `arm_start_camera.json`；`against-rome-editor.exe --game <副本> --map ENDL_005 --validate-map --lang zh` 0 錯誤、1 警告（`scenario-team-no-presence`：隊伍 1 只由事件生成，屬預期）；`cargo test --workspace --locked --no-fail-fast` **289 組、2875 passed、0 failed、25 ignored**。
- **安裝狀態**：成品（不含 `.arm_backup.*`，56 檔）已覆蓋到安裝版 `MAPS\ENDL_005`，逐檔 SHA-256 相符；成品另存 `re_workspace\story-map-the-last-granary\ENDL_005`；原 `ENDL_005` 備份在 `%TEMP%\arm-ENDL_005-backup-20261115`（55 檔）。**ENDL_005 目前是劇情地圖、尚未還原**（使用者要玩）。還原需覆蓋 55 檔並刪除 `arm_start_camera.json`。
- **未驗證**：遊戲內載入、訊息顯示、敵軍生成與尋路、勝負結算、難度平衡——全部尚未在執行中的遊戲觀察到。
- 視窗化包裝診斷（Agy，已獲使用者同意安裝；Claude 事後核對還原）：專案內建 `ThirdParty\dgVoodoo2` 以 `FullScreenMode=false` 裝入遊戲根目錄後，`Against_Rome.exe` 於 6～14 秒內自行結束、無視窗（只留 DDraw：6 秒、ExitCode -1；只留 D3D8：14 秒、ExitCode 0，兩種解析度設定皆同）。包裝檔已全部移除，根目錄檔案清單與測試前一致。代理仍無法擷取遊戲畫面。

## 2026-11-15 Claude：遊戲內驗收嘗試（已獲使用者授權）— 工具擷取不到遊戲畫面，未完成；ENDL_005 已還原
- 使用者改為授權控制「Against Rome」視窗。流程：scratch 遊戲根目錄副本內以 `ingame_acceptance_save` 走編輯器 Safe Save（`Saved safely in one transaction (7 files, 0 cache deletions)`）→ 安裝版 `MAPS\ENDL_005` 備份到 `%TEMP%\arm-ENDL_005-backup-20261115`（55 檔 SHA-256 基準）→ 把存檔結果覆蓋進 `MAPS\ENDL_005` → 啟動 `Against_Rome.exe`。
- 結果：遊戲程序啟動且 `Responding=True`、桌面解析度切到 1024×768，但 computer-use 截圖只擷取到桌面，**看不到遊戲的獨占全螢幕畫面**（等待約 2 分鐘、重新叫到前景皆同）。看不到畫面便未做任何選單操作；**地圖是否能在遊戲中載入、開局與事件行為仍未驗證**。（2026-10-27 的紀錄顯示 Codex 的 CUA 當時可擷取到主選單，差異在擷取工具。）
- 收尾：已結束遊戲程序；刪除 4 個新增檔（3 個 `.arm_backup.*`、`soundscape.sndz`）並自備份還原，**55/55 SHA-256 與備份基準相符**；解析度已恢復。`%TEMP%` 備份保留。未動遊戲目錄其他檔案。
- 下一步建議：由使用者親自驗收，或改以視窗化／dgVoodoo 視窗模式啟動遊戲後再讓代理擷取畫面。

## 2026-11-15 Claude：編輯器 Safe Save 實檔往返驗收工具與結果；遊戲內驗收被使用者拒絕
- 新增 `apps/against-rome-editor/tests/ingame_acceptance_save.rs`（`#[ignore]`）：以 `AR_ACCEPT_MAP_DIR` 指向「遊戲根目錄副本內的 `MAPS\<自製地圖>`」，走 `EditorApp::set_loaded_map` → `safe_save_current` → 重新載入。拒絕路徑含 `program files` 的目標。
- 實測（scratch 內複製 `SYSTEM` 與 `MAPS\ENDL_005` 的副本，測完已刪除）：`Saved safely in one transaction (7 files, 0 cache deletions)`，重新載入成功；原有 55 個檔案 SHA-256 全部不變，只新增 3 個 `.arm_backup.*` 與 `soundscape.sndz`。若工作副本不在遊戲根目錄結構內，Safe Save 會以 `alias-catalog-missing` 正確拒絕。
- **遊戲內驗收未執行**：請求控制「Against Rome」視窗時使用者拒絕（`user_denied`）。未修改已安裝遊戲的任何檔案（`ENDL_005` 未被覆寫）。此項需由使用者親自進行：把編輯器存過的自製地圖放入 `MAPS\ENDL_005`（先備份），進遊戲開局並確認事件。
- 已知待辦：Codex CLI Windows 沙箱 `setup refresh had errors`；Visual Studio 2026 缺 `link.exe`；新介面的桌面視窗操作未驗證。

## 2026-11-15 Claude＋Agy：補回 3D 視圖提示、小地圖提示與測試競態（第三批）
- `viewport_3d.rs`：抽出 `hud_controls_hint`，新增 `terrain_pick_mode` 的雙語操作提示；HUD 狀態列附加游標所在地塊座標。未動點擊／拖曳處理。新增 `terrain_pick_mode_hud_controls_hint_is_bilingual`。
- `minimap_ui.rs`：地圖影像上以 tooltip 顯示游標所在圖塊座標，標記圖例放進既有核取方塊的 hover 說明；未改視窗尺寸、影像矩形與點擊映射（前一次嘗試因此退化而還原）。新增 `format_hovered_tile_readout_supports_both_languages`。
- `tests/family_ui.rs`：暫存目錄名稱加入 `AtomicU64` 計數器。`tests/editor_tests.rs` 的同類修改被 Agy 寫入字面 `` `r`n `` 而無法編譯，已還原（該處用 `create_dir_all`，不會因同名而失敗）。
- 驗證：`cargo test --workspace --locked --no-fail-fast`（rust-lld 環境）**287 組、2875 passed、0 failed、23 ignored**。
- 桌面驗收嘗試：以 scratch 內的 `ENDL_000` 副本啟動 `against-rome-editor.exe --map <dir>`，視窗建立且 `Responding=True`；但電腦操作工具只接受「開始」選單內的應用程式，無法授權開發版執行檔，`PrintWindow` 也擷取不到 OpenGL 內容（全白），因此**新介面的實際視窗操作仍未驗證**。

## 2026-11-15 Claude（派工）＋ Agy／Codex 子代理：第二批 10 主題（存檔安全、設計檢查、文件、測試競態）
- 派工：Codex 5 ＋ Agy 5（明確指定）。**Codex CLI 在本機幾乎每次都因 Windows 沙箱 `helper_unknown_error: setup refresh had errors` 無法啟動**（兩批共 15 個 Codex 任務只有 6 個成功），其餘由 Agy 備援。Agy 多次交回未編譯或重複貼上的程式碼，由 Claude 修正或還原。
- 已整合（Claude 修正後通過測試）：
  1. `app.rs`：`effective_map_settings`／`map_settings_warning`，把 `MapSettings::validate_bilingual` 接到 `save_transaction`（無效時以 `boden.ini validation` 阻擋存檔）、水位超過 255 顯示警告；未儲存變更對話框新增「儲存並繼續 / Save & Continue」（有設計警告時先走既有確認流程，存檔成功後才執行待辦動作）。
  2. `design_check_ui.rs`：新增地圖層級規則 `check_team_no_presence_issues`（事件引用但無任何生成物的隊伍）與 `check_starting_buildings_too_close_issues`（Agy 重複貼上的兩份定義已刪除）。
  3. `scenario_ui.rs`：`EventBrowser::indices` 限定測試建置（消除警告）；新增 `loaded_fixture_inline_errors_follow_edits_in_both_languages`（確認五類欄位旁雙語提示原本已存在）。
  4. `ambience_ui.rs`：音效區域搜尋、`validate_soundscape_zone` 雙語驗證（座標 0..=16384、半徑、音量；Agy 貼了四份，已刪成一份）。
  5. `maps_ui.rs`、`family_ui.rs`、`console.rs`、`editor_settings.rs`：地圖目錄／family 清單／主控台說明／設定載入的補強（細節見 diff；Agy 最終報告被截斷，Claude 只驗證了編譯與測試，未逐項人工審查行為）。
  6. 測試暫存目錄競態：`install_integrity_regressions.rs`、`family_differential.rs`、`native_probe_cli.rs` 加入 `AtomicU64` 計數器。`apps/against-rome-editor/tests/editor_tests.rs`、`family_ui.rs` 有同樣寫法，尚未修。
  7. `README.md`：地圖編輯器章節依實際介面文字更新，新增設計者工作流程與已知限制。
- **已還原、未納入**：`viewport_3d.rs`（Agy 的 HUD／越界提示改動重複貼上、括號不成對、從未編譯）；`minimap_ui.rs`（圖例列使既有的視窗定位與點擊導覽測試失敗，屬行為退化）。兩項需求仍未完成。
- 驗證：`cargo test --workspace --locked --no-fail-fast`（rust-lld 環境）**287 組、2873 passed、0 failed、23 ignored**。`against-rome-editor.exe --smoke-test` 通過；`--game "C:\Program Files (x86)\Against Rome" --validate-map --lang zh` 唯讀檢查 40 張地圖、0 張有錯誤（此兩項以第一批提交 8c2873c 的建置執行，未以第二批建置重跑）。
- 未驗證：所有新介面的實際桌面視窗操作；遊戲內載入自製地圖、開局與事件行為；`is_water_above_max_height` 的 255 上限是否符合遊戲實際行為。未修改已安裝遊戲。

## 2026-11-15 Claude（派工）＋ Agy／Codex 子代理：10 主題並行的設計者功能補強
- 派工：第一輪 10 個子代理並行（實際分配 Agy 9、Codex 1），每個只改自己的檔案；第二輪 5 個修正任務（Codex 4 成功、1 個因 Codex Windows 沙箱 `setup refresh had errors` 失敗後由 Agy 接手）。Claude 負責整合、修正與驗證。
- **環境問題（重要）**：本機 Visual Studio 2026 安裝不完整（`vswhere` 回報 `isComplete=False`，`VC\Tools\MSVC\14.51.36231\bin` 為空），`link.exe` 不存在，所有 `cargo` 建置都會失敗。暫行作法（未更動系統）：PowerShell 先設定
  `$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER="$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-msvc\lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe"`、
  `$env:LIB="<MSVC 14.51.36231>\lib\x64;<Windows Kits 10.0.26100.0>\Lib\um\x64;...\ucrt\x64"`。Git Bash 的 `/usr/bin/link.exe` 會誤被當成連結器，請用 PowerShell。修復 VS 安裝後即可不用此作法。桌面套件名稱為 `against-rome-editor-app`（`-p against-rome-editor` 是 native crate，不含 UI 測試）。
- 變更（皆無磁碟／序列化格式變更，未動 `app.rs`）：
  1. `textures_ui.rs`：保留並完成先前未提交的 `preview_brush` 唯讀試算；新增 `brush_validation_error` 供 `paint`／`preview_brush` 共用，無效輸入時停用按鈕並顯示雙語原因。
  2. `scenario_ui.rs`：刪除事件改為兩段式確認（`pending_delete_event`，切換選取／復原／重載時清除）；新增「敵對外交」「開局提示訊息」一鍵預設（單步復原、去重）。
  3. `design_check_ui.rs`：新增 `scenario-repeat-zero-delay`（附「延遲設為 1 秒」快速修正）與 `scenario-diplomacy-same-team`（僅定位、不自動修正）。Codex 核對劇本模型驗證與預檢確實會拒絕這兩種情況，故維持錯誤等級；文案已移除未經實機證實的「遊戲卡死」說法。
  4. `placement_ui.rs`：多選摘要 `multi_select_summary`、X／Z 對齊至基準物件（單步復原；部分失敗時已套用的位移仍記入復原）、雙語拒絕訊息。Claude 補上實際載入 fixture 的 `align_selection_moves_to_anchor_as_one_undo_step`。
  5. `landscape_ui.rs`：侵蝕前唯讀選區摘要（圖塊／頂點數、高度範圍），座標無效時停用按鈕；規劃／拒絕訊息雙語化。
  6. `environment_ui.rs`、`map_settings.rs`：植被散布在未載入地形時明確拒絕、重設預設值按鈕；`MapSettings::validate_bilingual`、`is_water_above_max_height`（後兩者目前只有單元測試，尚未接到介面）。
  7. `spawn_placement_ui.rs`：已放置物件清單上方顯示各隊物件數與小隊兵力合計。
  8. `ready_to_test_ui.rs`、`packaging_ui.rs`：遊戲內驗收四項勾選並納入可複製報告（不含本機路徑）；匯出分頁顯示預檢錯誤警告與匯出檔案／大小清單。
  9. `skirmish_wizard_ui.rs`：精靈第 1、2 步即驗證地圖名稱（重用 `maps_ui::map_name_error`），「下一步」停用原因直接顯示。
  10. `balance_summary_ui.rs`：起始腳本兵力差異提示（唯讀，註明未計入放置單位與資源）。
- 驗證：`cargo test --workspace --locked --no-fail-fast`（上述 rust-lld 環境）287 組、2861 passed、2 failed、23 ignored；兩項失敗處理後 `cargo test -p against-rome-editor-app --locked` 全數通過（lib 1028 passed、0 failed、6 ignored，含 `ui_literal_sweep`）。另一項 `against-rome-modifier` `install_integrity_regressions::widescreen_...` 為既有的暫存目錄命名競態（`process id + nanos` 於平行測試相撞，`AlreadyExists`），單獨重跑 3 次皆 3 passed，與本次變更無關、尚未修正。修正後未再重跑整個 workspace 一次。
- 未驗證：所有新介面的實際桌面視窗操作與遊戲內行為；未修改已安裝遊戲。
- 已知待辦：`scenario_ui.rs:215` `indices` 未使用警告；`textures_ui.rs` 被 Git 視為 binary（既有狀況，diff 需 `--text`）；`delegate_parallel` 的 `agent: auto` 並未平均分配，需要 Codex 時請明確指定 `agent: codex`。
