# Models that find people

Three small neural networks of [MediaPipe](https://ai.google.dev/edge/mediapipe) by Google. They
are built into the app, and run only on the computer of the user (`crates/lumenark-people`).

| File | What it finds | Original file | Model card |
|---|---|---|---|
| `faces.onnx` | Faces in a picture of 192×192 pixels | [`face_detection_full_range.tflite`](https://storage.googleapis.com/mediapipe-assets/face_detection_full_range.tflite) | [BlazeFace (Full Range)](https://storage.googleapis.com/mediapipe-assets/MediaPipe%20BlazeFace%20Model%20Card%20(Full%20Range).pdf) |
| `landmarks.onnx` | 478 points of a face, 256×256 | `face_landmarks_detector.tflite` in [`face_landmarker.task`](https://storage.googleapis.com/mediapipe-models/face_landmarker/face_landmarker/float16/latest/face_landmarker.task) (a ZIP file) | [Face Mesh V2](https://storage.googleapis.com/mediapipe-assets/Model%20Card%20MediaPipe%20Face%20Mesh%20V2.pdf) |
| `parts.onnx` | Hair, skin, clothes, and other things that people wear, 256×256 | [`selfie_multiclass_256x256.tflite`](https://storage.googleapis.com/mediapipe-models/image_segmenter/selfie_multiclass_256x256/float32/latest/selfie_multiclass_256x256.tflite) | [Multiclass Segmentation](https://storage.googleapis.com/mediapipe-assets/Model%20Card%20Multiclass%20Segmentation.pdf) |

- **License:** [Apache-2.0](LICENSE-MediaPipe.txt), as stated in all three model cards. It does not
  restrict what users do with their photos
- **Changes:** converted from TensorFlow Lite to ONNX, which `tract` reads, and all weights have half
  precision
- **Not for:** recognizing who somebody is. The app never does that, and the model cards rule it
  out

SHA-256 of the original files:

```text
3698b18f063835bc609069ef052228fbe86d9c9a6dc8dcb7c7c2d69aed2b181b  face_detection_full_range.tflite
64184e229b263107bc2b804c6625db1341ff2bb731874b0bcc2fe6544e0bc9ff  face_landmarker.task
c6748b1253a99067ef71f7e26ca71096cd449baefa8f101900ea23016507e0e0  selfie_multiclass_256x256.tflite
```

Convert a file again, and then run the tests of `lumenark-people`, which compare the results with
those of the original runtime:

```bash
pip install numpy onnx tflite
python3 assets/people/convert.py face_detection_full_range.tflite assets/people/faces.onnx
```
