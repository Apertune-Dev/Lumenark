# Tasks: Prefer Photos With Sharp Faces and Open Eyes

## 0. Before the start
- [x] The plan was to wait until users tried the hint about sharpness. The maintainer asked for faces and eyes before, so
      it was not waited for

## 1. Measure
- [x] Find public photos with open and closed eyes that may be used for measuring, and note their licenses
- [x] Compare the distance between the eyelids with the MediaPipe network. An own network was not needed
- [x] Measure the sharpness of faces in photos with a sharp background
- [x] Choose the limits ([evaluation](evaluation.md)). There were too few photos for a result of each kind of eyes
- [x] No ADR, because there is no new model

## 2. Find out
- [x] Match faces between the photos of a group, without recognizing people
- [x] Sharpness of faces, and closed eyes
- [x] Search in the background, only in groups, and stop it with the view

## 3. Show
- [x] Marks with their reason in the import view
- [x] Start the comparison with a good photo
- [x] Faces of both photos next to each other
- [x] The same in the comparison of the Library
- [x] A setting to turn it off

## 4. Finish
- [x] Merge the spec, archive the change, and add checks by hand with real photos of people

## How unclear points were understood
- "At a large size" is a row of faces below each photo, and **F** shows them instead of the photos. **F** did open the
  focus mode of a hidden photo in the comparison of the Library, which was a mistake
- A photo that the user looks at never changes its place when the search ends. Groups that the user decided about, too,
  only get marks
- One setting is for new photos and for the Library, because both show the same
- Photos of different sizes are not compared with each other, but those of each size are. One that is known to
  be sharper is the start, and one that could not be compared only if there is no such photo
- Turning the setting off also hides marks that are there already, and keeps all decisions
- The review in the Library waits for a first group of up to 8 photos. Larger ones get their marks while it is open
- "Covered" faces: a face that is not found has no hint. Sunglasses are not recognized as such
- Somebody who is missing or blurred in one photo counts like closed eyes for the start, or hiding would be better
