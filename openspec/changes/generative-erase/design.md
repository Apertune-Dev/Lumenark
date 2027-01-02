# Design: Generative Erase

This is a plan with what was learned before the work stopped. Nothing of it is in the application.

## Open decision

Which network to use, and how users get it:

| Option | For | Against |
|---|---|---|
| LaMa inside of the app | Works at once and offline, like noise removal | Trained with photos that only allow research. The app gets about 50 MB larger, and the file stays in the history of the repository |
| LaMa as a download on first use | A smaller app | The same training photos. Needs a connection once, a place for the file, and the consent and checks of model downloads |
| A network of our own | Full control over the training photos | Much work, and probably worse for a long time |

**LaMa would depart from earlier decisions.** Its license fits, but the project rejected networks that were trained with
research-only photos for people ([ADR-045](../../../docs/decisions/045-small-models-find-people-and-are-part-of-the-app.md)), for the sky
([ADR-050](../../../docs/decisions/050-an-own-small-model-finds-the-sky.md)), and for noise
([ADR-057](../../../docs/decisions/057-an-own-network-removes-noise-before-all-edits.md)). The requester asked for a ready-made network with a
fitting license, and did not decide about its training photos. Whoever accepts LaMa must say in the new decision why this
case is different.

## Networks that were compared

| Network | License | Result |
|---|---|---|
| [LaMa](https://github.com/advimman/lama) ("Big LaMa") | Apache-2.0 | Convincing on the photos that were tried |
| [MI-GAN](https://github.com/Picsart-AI-Research/MI-GAN) | MIT | Smaller, but visibly worse on the same photos |

Both were trained with the photos of Places, whose terms allow only research and education. The licenses of the networks
do not mention this.

## What was measured

- LaMa became an ONNX file of 51.6 MB, with its Fourier transforms as matrix products, and most weights with 8 bits.
  Its painted pixels differed from those of the original network by 0.004 to 0.011 on average (of 1) in three photos.
- With 8 bits for all weights, the colors got a green cast. Small layers at the start and end need 16 bits.
- `tract` runs the file on the processor with the same result as ONNX Runtime. One square of 512 pixels took about 7
  seconds on a cloud computer with 4 cores, after 4 to 5 seconds of preparation.
- It was never tried on a graphics card.

## Plan

- **What is saved:** the strokes, and the small picture that the network painted. Opening, exporting, and assistants then
  need no network, and a better network later does not change old photos. This differs from noise removal, which is
  calculated again each time.
- **Details:** the network sees 512 pixels at each side, so its picture is blurred in a large photo. Fine details come
  from similar parts of the photo, always the same way, each time when the photo is shown.
- **Place in the edits:** a repair, so it is below the lens correction, all adjustments, and all layers. Masks and
  pickers see the photo without the object.
- **Noise removal** comes before repairs. If it changes later, the saved picture stays, but the details around its pixels
  come from the photo as it is then.
- **Colors:** the network gets colors with a limited brightness, scaled for each square, so that light above white
  does not get lost.
- **Long objects,** such as power lines, are painted in several squares, one after the other.
- **The user starts it:** strokes are collected first, and **Erase** starts the network for all of them. If it ran after
  each stroke, rests of a partly covered object would be painted again as ghosts.
- **In the background:** with progress, and with a way to stop.
- **Moving:** an erased object cannot be moved or resized, because something else is behind it at another place. It is
  also left out when repairs are copied to other photos.

## Unfinished code

A part of the code was written in the edit format, the image crate, and the services. The tests of the image part passed.
The services were never compiled, and there is no interface, no tool for assistants, and no try in the running app.
It is not in the repository.
