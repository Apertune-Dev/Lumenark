# Using a Lumenark Hub

A [Lumenark Hub](https://github.com/Apertune-Dev/Lumenark-Hub) is a server that you, or somebody you know, runs. Lumenark
works fully without one. While the Hub is turned off, Lumenark does not connect to it
([ADR-056](decisions/056-sharing-through-a-lumenark-hub.md)).

Today, you can connect computers, publish photos to galleries, and see what visitors say about them. The [roadmap](roadmap.md) says what is planned.

## Connect your first computer

1. Open **Settings → Collaboration** and turn on **Use a Lumenark Hub**.
2. Enter the server, for example `hub.example.com`. Leave the port empty unless the person who runs the Hub gave you one.
   You can also paste a whole address like `https://hub.example.com:8443`.
3. Choose **Connect**. Nothing is sent before.
4. If the Hub is new, choose **The Hub is new**, and then **Set up the Hub**.
5. Save the **recovery code**, for example in a password manager. It is the only way back if you lose all your computers.
   Lumenark does not store it, and the Hub does not show it again.

## Add another computer

1. On a computer that is connected, choose **Add a computer**. The code works once, for 10 minutes.
2. On the new computer, connect to the same server, choose **I have a code**, and enter it.

The new computer gets **all of your rights**. Never give a code to somebody else.

## Remove a computer, or get back in

| Situation | What to do |
|---|---|
| A computer was lost or sold | **Remove** it from the list on another one. It loses its access immediately |
| You no longer want to use the Hub on this computer | **Disconnect this computer** |
| You lost all your computers | Connect a new one with **I lost my computers** and the recovery code. All others lose their access. The code only works once, and there is no new one |

Turning the Hub off only stops the connections. The computer keeps its access and can be turned on again. Photos and edits
always stay on the computer.

## Publish photos to a gallery

A gallery is a page with a link. Everybody who has the link can open it until it ends.

1. Choose **Export** in Develop or the Library, and then **Gallery** at the top right. **Both** also saves files.
2. Choose the format, size, and quality of the pictures, and the watermark. They have the edits, sharpening, and watermark
   like exported files. A project with its own watermark uses that one. Originals are never sent.
3. Choose **Publish…** and answer the questions:

| Question | What it means |
|---|---|
| Gallery | A new one with a name that visitors see, or one that you have already |
| Visitors may | **View**, **Comment**, or **Comment and rate**. Nobody can edit your photos |
| Bring back into Lumenark | Which of these you want to see in the Library. Visitors can give them in any case |
| The link ends | In 7 days to a year, or on a date |
| Send with the photos | Only what you turn on is sent. **Location** is off for each new gallery |

The photos are sent in the background. If the Hub is busy or cannot be reached, Lumenark waits and continues. You can also
close Lumenark: the rest is sent after the next start. The link appears when all photos were sent. A photo that fails does
not stop the others.

A Hub accepts 10 requests per minute unless it is configured differently, and each photo needs two. So 100 photos take
about 20 minutes. Who runs the Hub can raise this with `HUB_RATE_LIMIT_PER_MIN`.

Publishing a photo again in the same gallery replaces its picture and keeps the comments. Browsers of visitors can show the
old picture for some time. Titles and other metadata stay as they were published.

### Feedback of visitors

Lumenark asks for new feedback every 10 minutes while it is in front, and when you open **Menu → Galleries**. Photos with
something new have a badge in the Library until you have seen it. **Show only these** above the photos finds them.

Select a photo to see its feedback on the right:

- Stars and colors are below your own, with the name that the visitor entered. **Use** gives the photo the same rating or
  color yourself. You can undo that.
- Comments are in the thread between your own, with the name of the gallery.
- **Hide** hides something from all visitors. You can show it again.

Feedback never changes your own ratings, colors, or comments. It is not in sidecars or exports. It stays in Lumenark
when the gallery ends or the photo is taken out of it. Anybody with the link can enter any name that no other visitor of
the gallery uses, so a name proves nothing.

### Change or end a gallery

**Menu → Galleries** lists your galleries. There you can copy and open the link, change what visitors may do and when the
link ends, take photos out, and end the link. An ended link cannot be used again, but you can publish the photos in a new
gallery. Links that you created on another computer are listed as well, but only to end them.

Photos that you remove from the library stay in their galleries until you take them out there.

Taking a photo out or ending a link means that visitors cannot open it any more. The Hub 0.1 still keeps the picture files on
its disk. Only the person who runs the Hub can delete them.

## What is sent and stored

- After setup, the Hub knows the name of the computer and your name from **Settings → Collaboration**. Photos are only sent
  when you publish them.
- For a gallery, the Hub gets the pictures, the name, and the metadata that you turned on. The creator and copyright are only
  inside of the pictures. A picture can also contain the title and caption, and the camera and capture time, but only if you
  turned on both of a pair.
- The links of your galleries are in the catalog, and so in its backups. Restoring a backup pauses galleries that were not
  finished, because it can be an old one. You can continue them under **Galleries**.
- The key of the computer is only in the keychain of the operating system. Without a keychain, the setup stops before
  anything is sent. On Linux, this needs a service like GNOME Keyring or KWallet.
- The key belongs to one server. Another server needs its own setup.
- Settings profiles contain neither the server nor the key.

## Encryption and certificates

Lumenark only connects with HTTPS, except to a Hub on the same computer (`localhost`), where the usual port is 8080.

It trusts the same certificates as the operating system. If the Hub uses its own certificate authority, install that one
in the system. There is no switch to ignore certificates, because others could then read the key.
