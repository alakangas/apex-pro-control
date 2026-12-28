# Implementation references

The display encoders use the first-generation frame descriptions in [PeriHub's protocol notes](https://github.com/hex-dump/perihub/blob/main/docs/protocols/steelseries-apex.md). [Windows evidence](https://github.com/hex-dump/perihub/issues/111) covers ANSI hardware on firmware 4.16.8. The Nordic geometry is a separate approximation. The Nordic direct-lighting order follows 1,047 observed frames from the 1610. Each contains the same 105 identifiers and 220 bytes of zero padding. The earlier generic list included regional alternatives and the media button.

[SteelSeries OLED menu](https://support.steelseries.com/hc/en-us/articles/360030177951-Apex-Pro-Apex-Pro-TKL-Features-User-Manual) · [Rapid Trigger](https://support.steelseries.com/hc/en-us/articles/18742108024717-How-to-activate-Rapid-Trigger) · [Rapid Tap](https://steelseries.com/en-th/blog/how-to-use-rapid-tap-a-new-steelseries-keyboard-feature-1164)

No vendor binaries, configuration databases or recorded USB traffic are distributed.

## Desktop editor references

* [Corsair iCUE keyboard setup](https://help.corsair.com/hc/en-us/articles/360058862252-How-to-Set-up-Corsair-gaming-keyboards-in-iCUE-4-and-newer) informed layer visibility and individual key selection.
* [SignalRGB layouts](https://docs.signalrgb.com/gettingstarted/layouts/) informed spatial interpolation across a physical layout.
* [Wootility per-key actuation](https://help.wooting.io/article/97-how-to-adjust-your-actuation-point) informed the relationship between the selection and actuation controls.
