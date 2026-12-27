# Using a Lumenark Hub

A [Lumenark Hub](https://github.com/Apertune-Dev/Lumenark-Hub) is a server that you, or somebody you know, runs. Lumenark
works fully without one. While the Hub is turned off, Lumenark does not connect to it
([ADR-056](decisions/056-sharing-through-a-lumenark-hub.md)).

What works today is connecting computers. The [roadmap](roadmap.md) says what is planned.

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

## What is sent and stored

- After setup, the Hub knows the name of the computer and your name from **Settings → Collaboration**. No photos are sent.
- The key of the computer is only in the keychain of the operating system. Without a keychain, the setup stops before
  anything is sent. On Linux, this needs a service like GNOME Keyring or KWallet.
- The key belongs to one server. Another server needs its own setup.
- Settings profiles contain neither the server nor the key.

## Encryption and certificates

Lumenark only connects with HTTPS, except to a Hub on the same computer (`localhost`), where the usual port is 8080.

It trusts the same certificates as the operating system. If the Hub uses its own certificate authority, install that one
in the system. There is no switch to ignore certificates, because others could then read the key.
