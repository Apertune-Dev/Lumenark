# Design: Tested Cameras

- **The picture of the camera is the reference.** Nearly every RAW file has one. It shows which side is up and roughly which
  colors are right, without another RAW developer. Cameras have styles of their own, so
  only the average color of 32 x 32 areas is compared, and the brightness only for the whole photo, and the limit is wide. A wrong white balance
  or color matrix is further away
- **A person also looks at the pictures.** The check saves each photo beside that of the camera, because numbers do not
  see stripes, wrong edges, or colored highlights
- **The check is an example of `lumenark-image`,** like the one for similar photos. It uses `flashraw` directly, but only to
  read the picture of the camera. The photo itself is opened in the same way as in the app
- **The small version for thumbnails is compared with the large one,** because it is decoded in another way
- **Photos come from RawDB,** and only those in the public domain. The older archive raw.pixls.us was not reachable when
  this was made
- **The list of photos is fixed,** with checksums, so that a new version of `flashraw` is compared with the same files
- **One photo does not prove a camera.** Many cameras have several kinds of compression, so the list for users names
  what was tested
