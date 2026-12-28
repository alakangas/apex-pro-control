# Implementation references

The display encoders use the first-generation frame descriptions in [PeriHub's protocol notes](https://github.com/hex-dump/perihub/blob/main/docs/protocols/steelseries-apex.md). [Windows evidence](https://github.com/hex-dump/perihub/issues/111) covers ANSI hardware on firmware 4.16.8. The Nordic geometry is a separate approximation. The Nordic direct-lighting order follows 1,047 observed frames from the 1610. Each contains the same 105 identifiers and 220 bytes of zero padding. The earlier generic list included regional alternatives and the media button.

[SteelSeries OLED menu](https://support.steelseries.com/hc/en-us/articles/360030177951-Apex-Pro-Apex-Pro-TKL-Features-User-Manual) · [Rapid Trigger](https://support.steelseries.com/hc/en-us/articles/18742108024717-How-to-activate-Rapid-Trigger) · [Rapid Tap](https://steelseries.com/en-th/blog/how-to-use-rapid-tap-a-new-steelseries-keyboard-feature-1164)

No vendor binaries, configuration databases or recorded USB traffic are distributed.

## Desktop editor references

* [Corsair iCUE keyboard setup](https://help.corsair.com/hc/en-us/articles/360058862252-How-to-Set-up-Corsair-gaming-keyboards-in-iCUE-4-and-newer) informed layer visibility and individual key selection.
* [SignalRGB layouts](https://docs.signalrgb.com/gettingstarted/layouts/) informed spatial interpolation across a physical layout.
* [Wootility per-key actuation](https://help.wooting.io/article/97-how-to-adjust-your-actuation-point) informed the relationship between the selection and actuation controls.

## Physical keyboard preview

The [2019 Apex Pro review and measurements](https://www.nikktech.com/main/articles/peripherals/keyboards/10493-steelseries-apex-pro-mechanical-gaming-keyboard-review?showall=1) give a case envelope of 436.7 × 139.2 × 40.3 mm without the wrist rest. The preview uses the first two dimensions for the plate. The full height includes the case, switches and caps. The [CHERRY mechanical drawing](https://www.smcelectronics.com/DOWNLOADS/CHERRYMX.PDF#page=4) provides a 19.05 mm pitch reference.

The [SteelSeries full-size ISO product photo](https://images.ctfassets.net/hmm5mo4qf4mf/4nOY8ok1nks3Vyp3wojAcu/a3505b004e79933f3cb7b01999ddfd4c/buyimg_apexpro_006_fr.png__1920x1080_crop-fit_optimize_subsampling-2-1920.png) informed the gaps between blocks, the raised function row, stepped Return, display and roller. Its French legends do not apply to the Nordic board. The [stock keyboard photos](https://www.rtings.com/keyboard/reviews/steelseries/apex-pro) show the chassis and [SteelSeries PrismCaps](https://steelseries.com/gaming-accessories/prismcaps) show the translucent skirt and backlit legends.

The renderer models a 6.25u spacebar, 1.25u bottom modifiers, 1.75u Caps Lock, 1.25u and 2.75u shifts, a 1.5u Return head with a 1.25u stem and 2u numpad keys. These are nominal ISO proportions. A 1u cap uses an estimated 18 mm base, 14.15 × 14.75 mm top and row-dependent height of 9.7–11.6 mm above the deck. Individual mould dimensions, row heights, light diffusion, legends and colours are visual approximations. Tilt is an orthographic viewing angle from overhead. The preview omits the wrist rest. All geometry and shading are generated locally. No photos or vendor art are shipped.
