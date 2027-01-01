# Translating Lumenark

All texts of the app are in one file per language. You need a text editor and no programming, and the app does not have
to be built again.

- [`en.ftl`](../crates/lumenark-app/src/locales/en.ftl) has all English texts and is the source for every translation
- [`de.ftl`](../crates/lumenark-app/src/locales/de.ftl) is a complete translation, and the sample to look at

A downloaded app has the same files in its `locales` folder: next to the program in an archive, in
`share/lumenark/locales` of an installed version, and in `Lumenark.app/Contents/Resources/locales` on macOS.

## Add a language

1. Copy `en.ftl` and give it the tag of your language as name, in lower case, such as `fr.ftl` or `pt-br.ftl`
2. Change the lines at the top:

   ```ftl
   # lumenark: tag = fr
   # lumenark: autonym = Français
   # lumenark: script = Latn
   # lumenark: direction = ltr
   # lumenark: origin = human
   # lumenark: review = unreviewed
   # lumenark: technical = validated
   ```

3. Translate the text after each `=`. Texts that you leave out stay English, so you can start with a few
4. In the app, open Settings → General → **Open language folder**, and put the file there
5. Choose your language in the list above that button. After each change of the file, choose it again to see the change

Problems of a file are below the list, with the line. The app never changes a language file.

You can correct a shipped language in the same way: copy its file into the folder, and change the copy. Your file is used
instead of the shipped one.

| Line | Values |
|---|---|
| `tag` | [Tag of the language](https://www.w3.org/International/articles/language-tags/), in lower case, such as `fr` or `pt-br` |
| `autonym` | Name of the language in the language itself |
| `script` | [Four letters](https://unicode.org/iso15924/iso15924-codes.html) for the script, such as `Latn`, `Cyrl`, or `Grek` |
| `variant` | Only if there are several forms of a language in a script |
| `direction` | `ltr`. The app cannot show languages from right to left (`rtl`) yet |
| `origin` | `human`, or `ai-assisted` if an AI wrote the first version. This stays, also after a review |
| `review` | `unreviewed`, or `reviewed` after somebody who speaks the language well has read all texts |
| `technical` | `validated`. A file with `unvalidated` is not used |

## Rules for the texts

The files use [Fluent](https://projectfluent.org/fluent/guide/).

- Do not change what is before the `=`. Lines with `#` are explanations for you
- `{ $name }` stands for a value. Keep each of them, but put it where your language needs it
- Texts with several forms list them. The one with `*` is used if no other fits. Translate the text after the brackets, but
  not the words in them:

  ```ftl
  photos-found = { $count ->
      [one] 1 photo found
     *[other] { $count } photos found
  }
  ```

  Numbers can have other forms in your language, such as `[few]` and `[many]`. Add or remove them as needed
- Continue a long text in the next line with spaces at its beginning
- Names stay as they are: Lumenark, file formats, and names of keys
- Labels should be short, because panels are narrow. Open the app with your language to see if they fit
- Links to other texts, functions, and invisible characters that change the direction of text are not allowed. A file with
  them is not used at all

## Contribute it

Open a pull request with your file in `crates/lumenark-app/src/locales/`, and add a line to the table below. The tests then
check the file. A shipped file must not contain texts that Lumenark does not know, but it can be incomplete. The project
owner accepts a language by merging the pull request.

`cargo test --workspace --bin lumenark localization` runs the same checks on your computer.

| Language | First version | Read by somebody who speaks it well |
|---|---|---|
| German (`de`) | 2026-12-29 by an AI agent (Claude by Anthropic) from the English texts, without data of users | Not yet |
| Finnish (`fi`) | 2026-12-29 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| French (`fr`) | 2026-12-29 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Japanese (`ja`) | 2026-12-29 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Korean (`ko`) | 2026-12-29 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Polish (`pl`) | 2026-12-29 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Portuguese (Portugal) (`pt-pt`) | 2026-12-29 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Russian (`ru`) | 2026-12-29 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Simplified Chinese (`zh-hans`) | 2026-12-29 by an AI agent (Claude by Anthropic) from the English texts, without data of users | Not yet |
| Spanish (`es`) | 2026-12-29 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Thai (`th`) | 2026-12-29 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Ukrainian (`uk`) | 2026-12-29 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Traditional Chinese (`zh-hant`), for Taiwan, Hong Kong, and Macau with words as in Taiwan | 2026-12-29 converted from the Simplified texts with OpenCC, then corrected by an AI agent (Claude by Anthropic) | Not yet |
| Brazilian Portuguese (`pt-br`) | 2026-12-30 by an AI agent (Mistral Vibe by Mistral AI), adapted from the European Portuguese texts, without data of users | Not yet |
| Czech (`cs`) | 2026-12-30 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Dutch (`nl`) | 2026-12-30 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Indonesian (`id`) | 2026-12-31 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Italian (`it`) | 2026-12-30 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Turkish (`tr`) | 2026-12-30 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Vietnamese (`vi`) | 2026-12-31 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Bengali (`bn`) | 2026-12-31 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Filipino (`fil`) | 2026-12-31 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Hindi (`hi`) | 2026-12-31 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Marathi (`mr`) | 2026-12-31 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Tamil (`ta`) | 2026-12-31 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Swedish (`sv`) | 2026-12-31 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Greek (`el`) | 2026-12-31 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Romanian (`ro`) | 2026-12-31 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |
| Hungarian (`hu`) | 2026-12-31 by an AI agent (Mistral Vibe by Mistral AI) from the English texts, without data of users | Not yet |

## For developers

- Text for users belongs into `en.ftl`, with an entry in `crates/lumenark-app/src/localization/messages.rs`. Tests fail if
  one of them is missing, if other values are used, or if UI code contains text itself
- `de.ftl` is complete, and a test keeps it that way: translate new texts in the same change. Other languages do not have to
  follow, because English fills the gaps
- Do not add an entry to a list of an existing text, such as `[brush]`. Other languages would show the last entry of their
  list for it. Give it a text of its own, or the whole list a new name
- If the meaning of an English text changes, give it a new name, so that old translations are not used for it
- Language files are untrusted input. Never weaken their checks in `localization/safety.rs` to make a file work
- AI agents set `origin = ai-assisted` and `review = unreviewed`, and never change `review` themselves. They add a line to
  the table above
