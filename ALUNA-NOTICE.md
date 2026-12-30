# ALUNA 0.2

Modified by ALIRAHIMI (December 2026).
Based on VODKA by skuza and contributors, licensed GPL-3.0-or-later (see LICENSE).
Changes: new theme, splash and branding, Persian interface (partial), 6 GB preset, launcher links and self-update removed.
Changes (December 2026): new nav and preset buttons, Vice City splash, Christmas layer, own ALUNA settings folder.
Legacy GPU preset values and engine routing adapted from SHADDER 12.0 (GPL-3.0-or-later); its Pascal and No-RT engines credit Daru, cicicitroen, JamieTheAnything and 2archiver.

Windows Developer Mode CPU boost and background-thread confinement (bgwork.rs) ported from SHADDER 12.0 / VCRR (GPL-3.0-or-later).

XeSS multi-frame unlock and pacing (xeunlock.rs, xepacing.rs, fgstats.rs) from VGLALALA/vodka-rdna 1.5.0 / VDL-FSR, after OptiScaler and AMD-NR (GPL-3.0).

Series S+ console profile (December 2026): DLSS Performance model and sharpening choices adapted from VIctory Suspect 2.3.0 (GPL-3.0-or-later), https://github.com/DKSus17/Suspect.

Series S+ (December 2026): runs on ALUNA's own engine and shader cache. Its software occlusion rasterizer (crates/larp-loader/src/occlusion.rs) is copied from VIctory Suspect 2.3.0 (GPL-3.0-or-later, by Suspect and the authors it credits). The separate VIctory Suspect engine is no longer used or packaged.

Series S+ (December 2026, later): in this profile only (`crates/larp-gpu/src/plus.rs`), the title's render phases run at a raised priority and the driver's shader cache leaves the working set from 4 GiB of free RAM instead of 2 GiB (the level of VIctory Suspect 2.3.0's ramtrim.rs, GPL-3.0-or-later). Translated shaders and their cache identity are unchanged.

Series S+ (December 2026, third step): one maker per buffer copy (after copyslab.rs) and a card memory reservation on 3 to 12 GB cards (after cardmem/reserve.rs), both of VIctory Suspect 2.3.0 (GPL-3.0-or-later); translated shader code is let go again when RAM is short.

ALUNA 0.3 (December 2026): lagoon sunset theme, new background, splash, F9/F10 look; live XeSS multiplier in F10; DLSS 6x retry and MFG Unlocker 1.8.0 accepted; Series S+ is now its own switch (alunaPlus) and lowers detail only; view, vehicle and ped distance per console profile.
ALUNA 0.3 (later): original splash art restored with layered effects; F9/F10 use the player's "A" icon and their own colours.

December 2026: "Nova" launcher layout, black and gold F9/F10 colours, PGO build script, ALUNA-Smooth.cmd (deferred lists off; default follows Tequila 0.5's finding, GPL-3.0-or-later, as an opt-in test).

December 26 2026: Christmas "Noel" launcher and F9/F10 colours. Launcher start no longer fails on the optional VODKA settings import; errors name the failing step. WebView recovery profile and title-heap residency priority ported from vodka-continued 1.1.2 Beta 2 (GPL-3.0-or-later; the latter after Darner PR 1180 by Baphomet).

ALUNA (2026-12-29): the panel mark is now an "A", panels start on the right, ALUNA colours, visible names changed, new native screen and entry sound, the launcher no longer looks in other folders for saves or settings.

ALUNA (2026-12-29): the native engine is now that of Tequila 0.8.2 (GPL-3.0-or-later, see engine-native/ATTRIBUTION.md), with ALUNA names, colours and mark.
