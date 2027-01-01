# Using a Lumenark Hub

A [Lumenark Hub](https://github.com/Apertune-Dev/Lumenark-Hub) is a server that you, or somebody you know, runs. Lumenark
works fully without one. While the Hub is turned off, Lumenark does not connect to it
([ADR-056](decisions/056-sharing-through-a-lumenark-hub.md)).

Today, you can connect computers, publish photos to galleries, see what visitors say about them, and share projects
between your computers and with other people. Everything here needs Hub 0.1.1 or later, including its pre-release
0.1.1-alpha1. **Settings → Collaboration** shows the version of your Hub. The [roadmap](roadmap.md) says what is planned.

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
2. On the new computer, connect to the same server, choose **I have another computer**, and enter it.

The new computer gets **all of your rights**. Never give such a code to somebody else. [Invite them](#invite-other-people)
instead.

## Remove a computer, or get back in

| Situation | What to do |
|---|---|
| A computer was lost or sold | **Remove** it from the list on another one. It loses its access immediately |
| You no longer want to use the Hub on this computer | **Disconnect this computer** |
| You lost all your computers | Connect a new one with **I lost my computers** and the recovery code. All others lose their access. The code only works once, so save the new one that you get |
| You do not find the recovery code, or somebody else has seen it | **New recovery code…** on a connected computer. The earlier one stops working |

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

A Hub accepts 600 requests per minute from each computer unless it is configured differently, and each photo needs two.
Who runs the Hub can change this with `HUB_KEY_RATE_LIMIT_PER_MIN`.

Publishing a photo again in the same gallery replaces its picture and keeps the comments. Titles and other metadata
stay as they were published.

### Feedback of visitors

New feedback appears within seconds, also while Lumenark is behind other windows. Without that connection, Lumenark asks
every 10 minutes while it is in front, and when you open **Menu → Galleries**. Photos with something new have a badge in
the Library until you have seen it. **Show only these** above the photos finds them.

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

## Share a project between your computers

Edits, ratings, keywords, descriptions, and comments of a shared project are the same on all computers that have it.

1. Choose **Share…** in the menu of the project (right click). The project is sent in the background.
2. On the other computer, choose **Menu → Shared projects** and then **Add to this computer**.

After that, changes appear on the other computers within seconds, also in the photo that is open there. The history of a
photo says who made each step, and you can go back to your own.

| Cloud next to the project | Meaning |
|---|---|
| With a check | Everything is synced |
| With arrows | Changes are sent or received |
| Crossed out | No connection. You can go on working, and the changes are sent later |
| With an exclamation mark | Something needs you. Click it |

Photos with large painted masks take longer, because all edits of a photo are sent together. While you go on painting,
they are sent less often. A Hub accepts up to 32 MiB of edits for a photo, which is more than a million painted points. If
there is another server in front of the Hub, such as nginx, it needs to accept that as well (`client_max_body_size`). If
something is too large, the project shows an exclamation mark, and the photo stays as it is on the other computers.

### Invite other people

Only the owner of the Hub can share projects, publish galleries, and invite people.

1. Right-click the project and choose **Invite and members…**.
2. Choose what they may do, and then **Create a code**. It works for one person, for 15 minutes.
3. Send them the code and the address of the Hub.

| Permission | What they can do |
|---|---|
| **View** | See the photos with all edits, and get the files |
| **Comment and rate** | Also write comments, give stars, and set color labels |
| **Edit** | Also change everything else, and add and remove photos |

In the same window, you can change the permission of somebody later, or remove them. After that, they get no more
changes. Nobody can take back what they already received.

With an invitation from somebody else:

- If this computer does not use the Hub yet, open **Settings → Collaboration**, connect to the server, choose **I was
  invited**, and enter the code and your name. The project appears in the sidebar and fills while it is synced.
- If it does, enter the code under **Menu → Shared projects**.

If a code has expired or was used, ask for a new one. What you may not change is disabled, and Lumenark says why. You
can still create a **virtual copy** of a photo and edit that. It stays outside of the project, and others do not see it.

If you lose a permission while you are offline, the changes that the Hub refuses stay on your computer. The cloud shows
that, and **Keep only here** ends it.

### The files of the photos

When you share a project, **Send original files** decides what others get:

| Setting | On the other computers |
|---|---|
| On (default) | A preview first, and then the original. After that, the photo can be edited there |
| Off | Only previews of up to 2560 pixels with the current edits. The photos can be rated and described, but not edited. Videos stay on your computer |

Files come from a computer that has the original, so Lumenark must be open there. The Hub only passes them on and deletes
its copy after that. It does not take files over 512 MB. How many there are is under **Menu → Shared projects**.

| Note on a photo | Meaning |
|---|---|
| **File not here yet** | No computer with the original was online yet |
| **Preview** | You can look at it, but edits need the original |
| **Waiting for a new preview** | Somebody edited the photo after the preview was made |

Files from others are in the folder `shared` next to the library, and never next to your own photos. Lumenark checks that an
original is the same file as on the other computer. Backups of the library do not contain these files.

Received files are only deleted in two cases, and always go to the trash of the system:

- The owner turned on **Delete files for everyone** in **Invite and members…**, and somebody removed the photo after that. It
  is off by default. A photo that you have changed since then, or with changes that were not sent yet, stays.
- You left the project or lost your access, and chose to delete them.

Files that you added yourself are never deleted.

### If two people change the same

Different values never get in the way of each other: one can rate a photo while another one edits it. If two change the
same value without knowing of each other, for example without a network, Lumenark asks. You see both edits next to each
other and choose **Keep mine** or **Use theirs**, for one or for all. Until then, each computer keeps its own.
Edits that are not used stay in the history of the photo. Other values do not.

### Remove photos, or stop sharing

- A photo that you remove from the project stays on the other computers, with a note about who removed it. There, you can
  bring its edits back, or remove it as well.
- **Stop sharing** makes it a normal project on this computer. If you also turn on **For everybody**, no computer gets
  changes any more. All of them keep what they have.
- **Leave…** ends your access to a project of somebody else, on all of your computers. You choose whether to keep it as a
  normal project, or to delete what you received. Photos that you added stay in any case.
- If the owner removed you, everything stays until you choose **Delete received files…** or **Keep as a normal project…**
  under **Menu → Shared projects**.
- Deleting the project in the sidebar only ends it on this computer.

Looks, camera profiles, and plugins are not shared. If one is not on the other computer, the photo looks different there,
and Develop says which one it needs.

## What is sent and stored

- After setup, the Hub knows the name of the computer and your name from **Settings → Collaboration**. Photos are only sent
  when you publish or share them.
- For a shared project, the Hub gets the names, edits, ratings, keywords, descriptions, locations, and comments of its photos,
  and for a while the files that other computers ask for. Whoever runs the Hub can read them.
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

It trusts the same certificates as the operating system. If the Hub uses its own certificate authority, you can install
that one in the system, or trust the certificate in Lumenark itself: when the certificate is not trusted, Lumenark shows
it before connecting — the server, who it is issued to and by, its validity, and its SHA-256 fingerprint — and sends
nothing, not even the key, before you decide. Compare the fingerprint with the one shown on the Hub, or ask the person
who runs it, so that you know that you trust the right certificate.

If you trust the certificate, Lumenark saves its fingerprint for that server and accepts it after a restart, without
asking again. If you decline, nothing is saved. When the Hub later presents a different certificate, Lumenark says so
and asks again; trusting replaces the saved fingerprint. Settings profiles contain neither the server, nor the key, nor
the trusted certificates.
