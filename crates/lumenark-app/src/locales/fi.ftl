# lumenark: tag = fi
# lumenark: autonym = Suomi
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (kehitysversio)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark joutui sulkeutumaan: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Valmis
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Käytetään hitaampaa prosessorirenderöintiä ({ $technical-details })
status-without-effect = Tehostetta “{ $name }” ei voi käyttää: { $technical-details }
error-folder-open = Kansion avaaminen epäonnistui: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Versio { $version }
settings-label = Asetukset
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Asetukset…
menu-plugins = Laajennukset…
menu-galleries = Galleriat…
menu-shared-projects = Jaetut projektit…
menu-import-history = Tuontihistoria…
menu-assistant-changes = Avustajien muutokset…
menu-catalog-backup = Luettelon varmuuskopio…
menu-about = Tietoja…
menu-exit = Lopeta
menu-tooltip = Valikko
module-library = Kirjasto
module-develop = Kehitys
module-export = Vienti
module-print = Tulostus
module-export-hint-library = Valitse ensin vietävät valokuvat
module-export-hint-photo = Avaa ensin valokuva
about-title = Tietoja Lumenarkista
about-credits = Kiitokset
about-license = Lisenssi:
about-home-page = Kotisivu
device-lost-saved = Näytönohjain lakkasi vastaamasta, ja Lumenark on suljettava. Muokkauksesi on tallennettu. Käynnistä Lumenark uudelleen.
device-lost-unsaved = Näytönohjain lakkasi vastaamasta, ja Lumenark on suljettava. Viimeisimpiä muokkauksiasi ei voitu tallentaa. Käynnistä Lumenark uudelleen.
exit-save-error = Viimeisimpiä muokkauksiasi ei voitu tallentaa: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}
status-video-opened = Video on avoinna oletussoittimessa
error-video-play = Videon toistaminen epäonnistui: { $technical-details }
error-thumbnail-create = Pienoiskuvan luominen epäonnistui: { $technical-details }
error-catalog-read = Luettelon lukeminen epäonnistui: { $technical-details }
status-other-edits = { $author } on muokannut myös tätä valokuvaa. Nämä muokaukset ovat historiassa
status-other-edits-assistant = Avustaja on muokannut myös tätä valokuvaa. Nämä muokaukset ovat historiassa
status-edits-saved-again = Muokaukset tallennetaan taas
error-edits-save-retry = Muokkausten tallentaminen epäonnistui, yritetään uudelleen: { $technical-details }
status-shared-photo-read-only = Jaetun projektin valokuvaa ei voi muokata. Luo muokkaamista varten virtuaalinen kopio
error-edits-read = Muokkausten lukeminen epäonnistui: { $technical-details }
error-soft-proof = Näyttövedos on pois käytöstä: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Tarkistetaan kirjastoa…
recovery-repairing = Korjataan kirjastoa. Tämä voi kestää muutaman minuutin…
recovery-replacing = Avataan kirjastoa…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: Tämä tiedosto on luettelo itse. Valitse varmuuskopio
    [backup-missing] Details: Varmuuskopio on kadonnut: { $path }
    [damaged-copy] Details: Kopio poikkeaa alkuperäisestä tiedostosta
    [catalog-unsupported-version] Details: Luettelon skeemaversio { $found } on uudempi kuin tuettu versio { $supported }
    [catalog-not-found] Details: Luetteloa ei löytynyt polusta: { $path }
    [catalog-in-use] Details: Luettelo on käytössä
    [catalog-damaged] Details: Luettelo on vioittunut: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = Kirjastosi on vioittunut
recovery-damaged-text = Osa tiedostosta, jossa kirjastosi ja muokkauksesi ovat, ei ole luettavissa. Valokuviisi ei kosketa. Lumenark voi yrittää korjata tiedoston, ja vioittunut tiedosto säilytetään.
recovery-damaged-open = Voit jatkaa ilman korjausta, mutta valokuvia voi puuttua, vaurio voi pahentua ja nyt tekemäsi muutokset voivat kadota.
recovery-wait = Korjausta varten odota, kunnes tuonnit, viennit ja muut tehtävät ovat päättyneet.
recovery-repair = Yritä korjata
recovery-show-backups = Näytä varmuuskopiot…
recovery-not-now = Ei nyt
recovery-close = Sulje Lumenark
recovery-try-again = Yritä uudelleen
recovery-incomplete-title = Kirjaston voi korjata vain osittain
recovery-saved-photos = { $count ->
    [one] { $count } valokuva voidaan pelastaa.
   *[other] { $count } valokuvaa voidaan pelastaa.
}
recovery-lost-photos = { $count ->
    [one] Vähintään { $count } valokuva katoaa kirjastosta. Sen tiedostoon ei kosketa, ja voit tuoda sen uudelleen.
   *[other] Vähintään { $count } valokuvaa katoaa kirjastosta. Niiden tiedostoihin ei kosketa, ja voit tuoda ne uudelleen.
}
recovery-lost-edits = { $count ->
    [one] { $count } valokuva palaa aiempiin muokkauksiin tai sillä ei ole niitä.
   *[other] { $count } valokuvaa palaa aiempiin muokkauksiin tai niillä ei ole niitä.
}
recovery-lost-others = { $count ->
    [one] Vähintään { $count } muu kohde katoaa, esimerkiksi historian vaihe, kansio tai avainsana.
   *[other] Vähintään { $count } muuta kohdetta katoaa, esimerkiksi historian vaiheita, kansioita tai avainsanoja.
}
recovery-left-projects = Jaetut projektit katkaistaan, jotta muille ei poisteta mitään. Voit liittyä niihin uudelleen.
recovery-lost-files = Kadonneiden valokuvien tiedostot
recovery-copy-files = Kopioi luettelo
recovery-backup = Uusin hyvä varmuuskopio on ajalta { $time } ja sisältää { $count ->
    [one] { $count } valokuva.
   *[other] { $count } valokuvaa.
}
recovery-no-backup = Varmuuskopiokansiossa ei ole kelvollista varmuuskopiota.
recovery-kept = Vioittunut tiedosto säilytetään, valitsitpa mitä tahansa.
recovery-use-repaired = Käytä korjattua kirjastoa
recovery-restore = Palauta tämä varmuuskopio
recovery-failed-title = Kirjastoa ei voi korjata
recovery-empty = Aloita tyhjällä kirjastolla…
recovery-empty-title = Aloitetaanko tyhjällä kirjastolla?
recovery-empty-text = Valokuvat jäävät paikoilleen, ja voit tuoda ne uudelleen. Uudessa kirjastossa ei ole muokkauksiasi, arvostelujasi, kansioitasi eikä avainsanojasi. Vioittunut tiedosto säilytetään.
recovery-empty-accept = Aloita tyhjänä
recovery-status-repaired = Kirjasto on korjattu, eikä menetyksiä löytynyt. Siinä on { $count ->
    [one] { $count } valokuva.
   *[other] { $count } valokuvaa.
} Vioittunut tiedosto säilytetään nimellä { $path }
recovery-status-replaced = Kirjasto on valmis. Vioittunut tiedosto säilytetään nimellä { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Asetukset
settings-page-general = Yleiset
settings-page-appearance = Ulkoasu
settings-page-import = Tuonti
settings-page-metadata = Metatiedot
settings-page-collaboration = Yhteistyö
settings-page-color = Näyttö ja tulostus
settings-page-pen = Kynä ja piirtoalusta
settings-page-export = Vienti
settings-page-codecs = Koodekit

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Sisäänrakennettu
    [installed] Asennettu
    [fallback] Yhteensopivuustila
    [not-offered] Ei tarjolla
   *[missing] Puuttuu
}
codec-operation = { $operation ->
    [opening] Avaaminen
   *[exporting] Vienti
}
codec-provider-built-in = Sisäänrakennettu
codec-provider-original-file-copy = Alkuperäisen tiedoston kopio
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Mukana toimitettu { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = HEIC-valokuvat tarvitsevat libheif-kirjaston, jossa on HEVC-dekooderi. Fedorassa asenna libheif-freeworld RPM Fusion -lähteestä; Ubuntussa ja Debianissa libheif1 ja libheif-plugin-libde265. Käynnistä sovellus sitten uudelleen
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Aina käytettävissä
    [installed] Asennettu
    [jxl-installed] Asennettu. Animaatioita, CMYK-värejä eikä erikoisvärejä tueta
    [avif-installed] Asennettu. 10-bittisessä HDR-viennissä käytetään mukana toimitettua enkooderia
    [avif-fallback] Yhteensopivuustila: järjestelmästä ei löytynyt AV1-enkooderia. 10-bittisessä HDR-viennissä käytetään aina mukana toimitettua enkooderia
    [dng-copy] DNG-vienti kopioi alkuperäisen tiedoston
    [not-offered] Tätä toimintoa ei tarjota
    [jxl-export-not-offered] JPEG XL -vientiä ei tarjota
    [heic-export-not-offered] HEIC-vientiä ei tarjota
    [raw-export-not-offered] RAW-vientiä ei tarjota; vie muotoon JPEG, PNG, TIFF, WebP tai AVIF
    [video-opening-not-offered] Videoita säilytetään valokuvien vieressä; muut ohjelmat toistavat ne
   *[video-export-not-offered] Videoiden vientiä ei tarjota
}
codec-format-video = Video
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = JPEG-, PNG-, TIFF- ja RAW-valokuvat ovat sisäänrakennettuja. HEIC, AVIF, WebP ja JPEG XL käyttävät tälle tietokoneelle asennettuja koodekkikirjastoja, joten avautuminen riippuu asennetuista kirjastoista. Apple ProRAWissa on oma JPEG XL -dekooderinsa Lumenarkin sisällä, eikä se tarvitse libjxlia. Asennettuasi koodeekin paina Hae uudelleen -painiketta.
codec-settings-rescan = Hae uudelleen
codec-settings-rescan-hint = Lataa koodekkikirjastot uudelleen esimerkiksi asennuksen jälkeen
codec-settings-rescan-status = Koodekkikirjastot haettiin uudelleen
codec-settings-format-header = Muoto
codec-settings-operation-header = Toiminto
codec-settings-status-header = Tila
codec-settings-provider-header = Tarjoaja ja ohjeet
settings-page-backup = Varmuuskopio
settings-page-ai = Tekoäly
settings-page-plugins = Laajennukset
settings-page-shortcuts = Pikanäppäimet
settings-metadata-creator = Tekijä ja tekijänoikeudet
settings-metadata-custom-fields = Mukautetut kentät
settings-metadata-custom-templates = Mukautettujen kenttien mallit
settings-metadata-sidecars = XMP-aputiedostot
settings-color-screen = Näytön värit
settings-color-hdr = Laaja dynamiikka (HDR)
settings-color-soft-proof = Näyttövedos
settings-export-defaults-hint = Nämä ovat samat valinnat kuin viennissä. Niitä käytetään jokaiseen valokuvaan, joka viedään ilman esiasetusta.
language-title = Kieli
language-system-default = Järjestelmän oletus
catalog-label-source = { $autonym } · Lähde
catalog-label-ai-draft = { $autonym } · AI-luonnos
catalog-label-ai-assisted-reviewed = { $autonym } · AI-avusteinen · tarkistettu
catalog-label-unreviewed = { $autonym } · Tarkistamaton
catalog-label-reviewed = { $autonym } · Tarkistettu
language-catalog-not-loaded = Luetteloa “{ $requested }” ei voitu ladata.
language-explicit-fallback = “{ $requested }” ei ole käytettävissä; käytetään { $active-name } ({ $active-tag }).
language-explicit-matched = “{ $requested }” vastaa asennettua kieltä { $active-name } ({ $active-tag }).
language-system-fallback = Mikään järjestelmän kieli ei vastaa asennettua luetteloa; käytetään { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Avaa kielikansio
language-open-folder-hint = Laita kielitiedostot (.ftl) tähän kansioon lisätäksesi tai korjataksesi kielen ja valitse kieli sitten uudelleen
language-progress = { $translated } / { $total } tekstiä on käännetty. Muissa käytetään englantia.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = Tiedostoa “{ $file }” ei voi käyttää: { $technical-details }
language-file-says-english = “{ $file }” ilmoittaa yhä olevansa englanti. Muuta sen alussa olevat rivit, jotka alkavat tekstillä “# lumenark:”
language-file-right-to-left = Tiedostoa “{ $file }” ei voi käyttää: Lumenark ei voi vielä näyttää oikealta vasemmalle etenevää tekstiä
language-file-outdated = { $count ->
    [one] “{ $file }” sisältää 1 tekstin, joka ei sovi tähän Lumenark-versioon. Siinä käytetään englantia.
   *[other] “{ $file }” sisältää { $count } tekstiä, jotka eivät sovi tähän Lumenark-versioon. Niissä käytetään englantia.
}
language-system-effective = Käytössä oleva kieli: { $active-name } ({ $active-tag }).
settings-profiles-title = Asetusprofiili
settings-profiles-description = Erilaisia asetusjoukkoja, esimerkiksi kotiin ja studioon.
settings-start-with = Aloitusvalinta
settings-show-filmstrip = Näytä filmirulla valokuvan alla
settings-read-ahead = Lue seuraava ja edellinen valokuva etukäteen
settings-read-ahead-hint = Ne avautuvat nopeammin, mutta tarvitsevat jopa 1 Gt muistia
settings-histogram = Histogrammi
histogram-brightness = Kirkkaus
settings-show-photo-map = Näytä kartta valokuville, joilla on sijainti
settings-map-privacy = Kartta tulee OpenStreetMapista, joka näkee, mitä aluetta katsot. Ilman karttaa Lumenark ei ota siihen yhteyttä, mutta näyttää silti koordinaatit ja paikan.
settings-restore-panel-layout = Palauta paneelien asettelu
settings-restore-panel-layout-hint = Palauta valokuvan viereiset paneelit alkuperäisille paikoilleen
status-panels-restored = Paneelit ovat taas alkuperäisillä paikoillaan
settings-interface-title = Käyttöliittymä
settings-reset-interface = Palauta käyttöliittymä…
settings-reset-interface-hint = Palaa siihen, miltä Lumenark näytti ensimmäisellä käynnistyskerralla
settings-reset-confirmation = Tämä palauttaa teeman, tekstin koon, paneelit ja niiden koot, filmirullan, histogrammin, pienoiskuvien koon, Lumenarkin aloitusnäkymän ja kielen arvoon Järjestelmän oletus. Tallentamattomat teeman muutokset menetetään.
settings-reset-preserved = Valokuvat, muokkaukset, tallennetut teemat, asetusprofiilit, pikanäppäimet ja kaikki muut asetukset säilyvät.
settings-reset-confirm = Palauta
dialog-cancel = Peruuta
status-interface-reset = Käyttöliittymä näyttää taas samalta kuin alussa
settings-import-description = Mitä ehdotetaan valokuvia tuotaessa. Voit muuttaa tätä joka kerta.
settings-import-photos = Tuo valokuvia
settings-new-raw = Uudet RAW-valokuvat
settings-sharpen-new-raw = Aloita terävöityksellä ja kohinanpoistolla
settings-sharpen-new-raw-hint = Kamerat tekevät saman JPEG-valokuvilleen. Kohinanpoisto riippuu ISO-arvosta. Jo kirjastossa olevat valokuvat eivät muutu.
settings-correct-lens-new-raw = Aloita korjatulla objektiivilla
settings-correct-lens-new-raw-hint = Käyttää objektiivitietokantaa tai kameran valokuvaan tallentamia tietoja. Jo kirjastossa olevat valokuvat eivät muutu.
settings-watched-folder = Valvottu kansio
settings-files = Tiedostot
settings-tethered-sessions = Tether-istunnot

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Tallenna profiiliksi…
profile-none = Ei mitään
profile-selected-changed = { $name } (muutettu)
profile-no-profiles = Ei vielä profiileja
profile-save-as = Tallenna nimellä…
profile-save-as-hint = Tallenna kaikki asetukset ja paneelien asettelu annetulla nimellä
profile-import = Tuo…
profile-import-hint = Lisää profiili tiedostosta ja ota se käyttöön
profile-undo-switch = Kumoa vaihto
profile-undo-switch-hint = Palauta aiemmat asetuksesi
profile-always-start = Käynnistä aina tällä profiililla
profile-always-start-hint = Asetusten muutokset säilyvät vain, jos päivität profiilin
profile-name-hint = Nimi
profile-rename = Nimeä uudelleen
profile-rename-menu = Nimeä uudelleen…
profile-replace = Korvaa
profile-save = Tallenna
status-profile-previous-restored = Aiemmat asetukset on palautettu
status-profile-renamed = Profiili nimetty uudelleen nimellä “{ $name }”
status-profile-deleted = Profiili “{ $name }” poistettu
status-profile-start-with = Lumenark käynnistyy profiililla “{ $name }”
status-profile-start-last = Lumenark käynnistyy viimeisimmillä asetuksilla
error-profile-use = Profiilin käyttäminen epäonnistui: { $technical-details }
profile-rejected-settings = Tämä Lumenark-versio ei voi käyttää: { $names }
error-profile-save = Profiilin tallentaminen epäonnistui: { $technical-details }
status-profile-applied = Profiilin “{ $name }” asetukset ovat käytössä
status-profile-saved = Profiili “{ $name }” tallennettu
error-profiles-save = Profiilien tallentaminen epäonnistui: { $technical-details }
status-profile-exported = Viety kohteeseen { $path }
error-profile-export = Profiilin vienti epäonnistui: { $technical-details }
error-profile-import = Profiilin tuonti epäonnistui: { $technical-details }
status-profile-imported = Profiili “{ $name }” tuotu
profile-import-missing-header = Ei tällä tietokoneella, joten oma asetuksesi säilyy:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Näytön väriprofiili: { $path }
    [soft-proof-profile] Näyttövedoksen profiili: { $path }
    [export-color-profile] Vientien väriprofiili: { $path }
    [export-folder] Vientien kansio: { $path }
    [import-folder] Tuontien kansio: { $path }
    [watched-folder] Valvottu kansio: { $path }
    [watched-destination] Valvotun kansion valokuvien kansio: { $path }
    [tether-folder] Tether-kuvauksen kansio: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Päivitä
profile-update-hint = Tallenna nykyiset asetukset profiiliin “{ $name }”
profile-update-disabled-hint = Asetukset ovat samat kuin profiilissa
profile-more = Lisää
profile-export-menu = Vie…
profile-export-hint = Tallenna se tiedostona toista tietokonetta varten. Se sisältää tekijä- ja tekijänoikeustekstisi sekä kansioiden nimet, mutta ei varmuuskopioiden asetuksia
profile-delete = Poista
profile-delete-hint = Nykyiset asetukset säilyvät ennallaan
profile-file-filter = Asetusprofiilit

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Mustapisteen kompensointi
settings-black-point-compensation-hint = Vaaleuttaa varjoja hieman, koska mikään tuloste ei ole yhtä tumma kuin näyttö. Ilman sitä hyvin tummien varjojen yksityiskohdat häviävät. Uudempien profiilien (versio 4) perceptuaaliset taulukot tekevät tämän aina.
settings-soft-proof-enabled = Näytä valokuva sellaisena kuin se näyttäisi tulostettuna
settings-soft-proof-no-profile = Profiili: Ei profiilia
settings-soft-proof-profile = Profiili: { $file-name }
settings-soft-proof-profile-hint = Tulostimen ja paperin ICC-profiili RGB- tai CMYK-väreille
file-filter-color-profiles = Väriprofiilit
settings-soft-proof-intent = Aie
rendering-intent = { $intent ->
   *[perceptual] Perceptuaalinen
    [relative-colorimetric] Suhteellinen kolorimetrinen
}
settings-gamut-warning = Gamutvaroitus
settings-gamut-warning-hint = Korostaa värejä, joita tulostin ei voi toistaa.
settings-watermark-enabled = Vesileima viennissä
settings-watermark-enabled-hint = Käytetään jokaisessa viennissä. Projektin vesileima ohittaa tämän.
settings-watermark-text = Teksti
settings-watermark-position = Sijainti
settings-watermark-size = Koko
settings-watermark-size-value = { $scale } leveydestä
settings-watermark-opacity = Peittävyys
settings-watermark-color = Väri
watermark-position = { $position ->
   *[top-center] Ylös keskelle
    [top-left] Vasemmalle ylös
    [top-right] Oikealle ylös
    [center-left] Vasemmalle keskelle
    [center] Keskelle
    [center-right] Oikealle keskelle
    [bottom-left] Vasemmalle alas
    [bottom-center] Alas keskelle
    [bottom-right] Oikealle alas
}
watermark-color = { $color ->
   *[white] Valkoinen
    [black] Musta
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Avustaja muutti kirjastoa
status-assistant-changed = { $count ->
    [one] Avustaja muutti valokuvan
   *[other] Avustaja muutti { $count } valokuvaa
}
status-assistant-edited-photo = { $author } muokkasi tätä valokuvaa. Voit kumota sen
status-assistant-edited-photo-default = Avustaja muokkasi tätä valokuvaa. Voit kumota sen
error-assistant-read-edits = Muualla tehtyjen muokkausten lukeminen epäonnistui: { $technical-details }
error-edited-elsewhere = Valokuvaa muokattiin samaan aikaan toisaalla
settings-assistants-title = Avustajat
settings-assistants-description = MCP:tä käyttävät avustajat, kuten Claude, voivat tuoda valokuvia, hakea kirjastostasi sekä arvostella ja muokata valokuvia. Tämä toimii myös Lumenarkin ollessa avoinna.
settings-assistants-allow-changes = Salli muutokset
settings-assistants-allow-changes-hint = Avustajat eivät voi koskaan poistaa valokuvia tai muuttaa alkuperäisiä tiedostoja
settings-assistants-install-instructions = Lisää tämä avustajasi MCP-asetuksiin ja käynnistä se uudelleen:
action-copy = Kopioi
status-assistant-settings-copied = Avustajasi asetukset kopioitu
settings-assistants-privacy = Avustajat voivat lähettää palveluntarjoajalleen kaiken näkemänsä, myös valokuvien esikatseluja.
settings-assistants-show-changes-hint = Mitä avustajat tekivät tässä kirjastossa
settings-assistants-show-changes = Näytä muutokset…
status-compare-on = Ennen/jälkeen-vertailu päällä — vedä jakajaa
status-compare-off = Ennen/jälkeen-vertailu pois päältä

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Valokuvat
error-open-photo = Valokuvan avaaminen epäonnistui: { $technical-details }
status-opening-photo = Avataan { $path }…
status-needs-original = Tämä tarvitsee alkuperäisen, joka on toisella tietokoneella eikä vielä täällä
error-open-image = Kuvan avaaminen epäonnistui: { $technical-details }
status-photo-loaded = Ladattu: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Ladattu: { $filename } ({ $width }x{ $height }). Muualla tehtyjä muokkauksia löytyi: { $fields }. Tuetut yleiskentät tuodaan, jos ne ovat yhteensopivia
opening-report-title = { $report-kind ->
   *[develop] Kehitysmuokkausten yhteensopivuus tiedostossa { $filename }
    [combined] Tuontiraportit tiedostolle { $filename }
    [comments] Kommenttien tuonnin ongelmat tiedostossa { $filename }
}
status-project-preset-applied = Projektin esiasetus "{ $preset-name }" otettu käyttöön
error-open-compare-photo = Vertailukuvan avaaminen epäonnistui: { $technical-details }
dialog-edits-save-confirm = Viimeisimpiä muokkauksiasi ei voitu tallentaa: { $technical-details }{ "\u000A\u000A" }Jatketaanko ja menetetäänkö ne?
error-file-missing = Tiedosto puuttuu tai sen asema ei ole kytketty: { $path }
error-photo-missing = Valokuva puuttuu tai sen asema ei ole kytketty
error-file-changed = Toinen ohjelma muutti tiedostoa tuonnin jälkeen: { $path }
error-project-folder-not-found = Projektin “{ $project }” kansio levyllä ei löytynyt: { $path }. Kytke sen asema tai valitse toinen kansio projektin asetuksissa
error-image-not-in-catalog = Valokuva ei ole luettelossa: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = Varmuuskopio on kadonnut: { $path }
error-restore-from-itself = Tämä tiedosto on luettelo itse. Valitse varmuuskopio
error-damaged-copy = Kopio poikkeaa alkuperäisestä tiedostosta
error-would-overwrite-original = Alkuperäisen kuvan päällekirjoittaminen estetään: { $path }
error-destination-exists = Kohdetiedosto on jo olemassa: { $path }
error-destination-required = Kamerassa tai muistikortilla olevat valokuvat on kopioitava kansioon
error-folder-missing = Tätä kansiota ei ole olemassa: { $path }
error-source-missing = Lähdekansio puuttuu tai sen asema ei ole kytketty: { $path }
error-destination-missing = Kohdekansio puuttuu tai sen asema ei ole kytketty: { $path }
error-copy-changed = Kirjastossa on tämä valokuva, mutta sen tiedosto puuttuu tai on muuttunut: { $path }
error-camera-locked = Kamera ei näytä valokuvia. Avaa lukitus ja salli tiedostojen käyttö, jos kamera pyytää
error-camera-in-use = Toinen ohjelma käyttää kameraa. Sulje ohjelmat, jotka näyttävät sen valokuvia, ja kytke kamera sitten uudelleen
error-camera-not-allowed = Järjestelmä ei salli pääsyä kameraan
error-camera-disconnected = Yhteys kameraan katkesi
error-camera-missing = Tämä kamera ei ole kytketty: { $camera }. Kytke se, käynnistä se ja jatka sitten
error-photo-not-on-camera = Valokuvaa ei enää ole kamerassa
error-job-missing = Tätä tuontia ei enää ole
error-job-running = Tämä tuonti on jo käynnissä
error-job-not-startable = Tämä tuonti on valmis
error-job-version = Toinen sovellusversio tallensi tämän tuonnin (muoto { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Projekti on yhä jaettu
error-no-camera-jpeg = Tällä valokuvalla ei ole kameran JPEG-versiota
error-destination-on-camera = Kohdekansio on kamerassa tai muistikortilla
error-camera-not-watchable = Vain kansioita voidaan valvoa, ei kameroita
error-relative-destination = Kohdekansio tarvitsee täydellisen polun
error-nested-rule = Älykansio ei voi perustua toiseen älykansioon
error-no-repair-source = Muut osat valokuvasta eivät ole tarpeeksi suuria. Käytä pienempää kokoa
error-repair-not-found = Korjausta ei enää ole
error-unknown-denoise-network = Tämän valokuvan kohina on poistettu sovelluksen uudemmalla versiolla
error-cancelled = Peruttu
error-no-subject = Siinä ei erotu kohdetta. Piirrä laatikko tiiviimmin sen ympärille tai käytä sivellintä
error-no-people = Tätä ei löytynyt valokuvasta. Ihmisten on oltava tarpeeksi suuria ja näkyvissä
error-no-faces = Valokuvasta ei löytynyt kasvoja. Niiden on oltava tarpeeksi suuria ja näkyvissä
error-no-sky = Tästä valokuvasta ei löytynyt taivasta. Käytä sen sijaan sivellintä tai liukumaa
error-lens-profile-library-full = Objektiiviprofiilien kirjasto saavutti tiedosto- tai dekoodatun koon rajan
error-no-lines = Selkeitä viivoja ei ole tarpeeksi. Piirrä joitakin seinien tai reunojen suuntaisesti
error-nothing-to-group = Ei tasoja ryhmiteltäväksi
error-reimport-changed = Aputiedosto tai luettelon tila muuttui uudelleen tuonnin esikatselun jälkeen: { $path }. Näytä esikatselu uudelleen
error-file-of-other-photo = Tämä tiedosto kuuluu kirjaston toiselle valokuvalle: { $path }
error-different-file = Tämä ei ole sama valokuva, koska sen sisältö on erilainen: { $path }
error-different-kind = RAW-tiedosto ja toinen muoto eivät voi korvata toisiaan: { $path }
error-preset-missing = Kehitysesiasetusta "{ $preset }" ei enää ole
error-camera-ambiguous = Useita tämän mallin kameroita on kytketty: { $camera }. Kytke vain oikea
error-not-a-brush = Maskin osa { $index } ei ole sivellin
error-mask-index-out-of-bounds = Maskin osan indeksi { $index } on sallitun alueen ulkopuolella
error-layer-not-found = Tasoa ei löytynyt: { $layer }
error-not-a-group = Taso { $layer } ei ole ryhmä
error-merged-not-added = Yhdistetty valokuva on tallennettu, mutta sitä ei voitu lisätä kirjastoon: { $technical-details } ({ $path })
error-camera-reported = Kamera ilmoitti virheestä: { $technical-details }
error-job-store = Tuonnin edistymistä ei voitu tallentaa: { $technical-details }
error-job-damaged = Tämän tuonnin tiedosto on vioittunut: { $technical-details }
error-network = Tekoälyverkon kutsu epäonnistui: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Mallipohjatiedostoa ei voi käyttää: { $problem-kind ->
    [no-templates-to-export] vietäviä mallipohjia ei ole
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] tiedosto ei ole JSON-objekti
    [no-valid-format] tiedostossa ei ole kelvollista muotoa
    [wrong-file-kind] kyseessä on toisentyyppinen tiedosto
    [no-valid-version] tiedostossa ei ole kelvollista versiota
    [unsupported-version] mallipohjatiedoston versiota { $problem-version } ei tueta; odotettiin { $problem-expected }
    [no-template-array] tiedostossa ei ole mallipohjataulukkoa
    [no-templates] tiedosto ei sisällä mallipohjia
    [template-not-object] mallipohja { $problem-index } ei ole JSON-objekti
    [template-unknown-fields] mallipohjassa { $problem-index } on tuntemattomia tai puuttuvia kenttiä
    [name-empty-or-whitespace] mallipohja { $problem-index } { $problem-name-debug }: nimi on tyhjä tai sen ympärillä on välilyöntejä
    [source-size-invalid] mallipohja { $problem-index } { $problem-name-debug }: lähteen koon on oltava äärellinen ja positiivinen
    [mask-image] mallipohja { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] kohdemaskilla ei ole kuvaa
        [not-an-object] kohdemaskin kuva ei ole objekti
        [no-valid-width] kohdemaskilla ei ole kelvollista leveyttä
        [no-valid-height] kohdemaskilla ei ole kelvollista korkeutta
        [invalid-dimensions] kohdemaskin mitat { $mask-width }×{ $mask-height } ovat virheelliset
        [no-valid-runs] kohdemaskilla ei ole kelvollisia jaksoja
        [incomplete-run] kohdemaskissa on vajaa jakso
        [invalid-value] kohdemaskissa on virheellinen arvo
        [invalid-run-length] kohdemaskissa on virheellinen jakson pituus
        [too-large] kohdemaski on liian suuri
        [runs-dont-match-dimensions] kohdemaskin jaksot eivät vastaa sen mittoja
        [expanded-masks-too-large] laajennetut maskit ovat liian suuria
        [expanded-masks-exceed-limit] laajennetut kohdemaskit ylittävät 64 MiB:n rajan
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] mallipohja { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] mallipohja { $problem-index } { $problem-name-debug }: muokkauskaavio sisältää asetuksia tasopinon ulkopuolella
    [no-layers] mallipohja { $problem-index } { $problem-name-debug }: mallipohja ei sisällä tasoja
    [layer-count-mismatch] mallipohja { $problem-index } { $problem-name-debug }: tasojen määrä ei vastaa sen muokkauskaaviota
    [edit-graph-validation] mallipohja { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = Lookia “{ $name }” ei voi käyttää: { $technical-details }
error-lens-profile-file = “{ $name }” ei voi käyttää objektiiviprofiilina: { $technical-details }
error-invalid-parameter = Virheellinen parametri: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Kuvan { $path } dekoodaus epäonnistui: { $technical-details }
error-image-heif = Tiedoston { $path } avaaminen epäonnistui: { $technical-details }
error-image-codec = Toiminto { $operation } ({ $format }) tiedostossa { $path } epäonnistui: { $technical-details }
error-image-unsupported-format = Tukematon kuvamuoto: { $format }
error-image-lens-correction = Objektiivikorjaus on tuetun numeroalueen ulkopuolella
error-image-io = IO-virhe: { $technical-details }
error-image-invalid-dimensions = Virheelliset kuvan mitat: { $width }x{ $height }
error-image-raw = RAW-tiedoston { $path } lukeminen epäonnistui: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Valitse 2–{ $count } valokuvaa
error-merge-not-raw = Vain RAW-valokuvat voidaan yhdistää. { $name } ei ole sellainen
error-merge-other-camera = { $name } on otettu toisella kameralla
error-merge-other-size = { $name } on erikokoinen
error-merge-unknown-exposure = { $name } ei kerro, miten se on valotettu
error-merge-other-scene = { $name } näyttää jotain muuta kuin muut valokuvat
error-merge-same-exposure = Valokuvissa on sama valotus
error-merge-other-focal-length = { $name } on otettu toisella polttovälillä
error-merge-no-overlap = { $name } ei ole riittävästi päällekkäin muiden valokuvien kanssa
error-merge-moved = Valokuvat eivät sovi yhteen. Kamera on saattanut siirtyä toiseen paikkaan niiden välillä
error-merge-write = Yhdistettyä valokuvaa ei voitu tallentaa: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Tietokantavirhe: { $technical-details }
error-catalog-not-found = Luetteloa ei löytynyt polusta: { $path }
error-catalog-unsupported-version = Luettelon skeemaversio { $found } on uudempi kuin tuettu versio { $supported }
error-catalog-name-exists = Nimi { $name } on jo käytössä täällä
error-catalog-entry-not-found = Kansiota tai avainsanaa ei löytynyt luettelosta
error-catalog-inside-itself = Mitään ei voi siirtää itsensä sisään
error-catalog-smart-folder = Älykansio sisältää sääntöään vastaavat valokuvat, ei muuta
error-catalog-project-nesting = Projektin on pysyttävä ylätasolla, sitä ei voi siirtää kansioon
error-catalog-rule = Älykansion sääntöä ei voi lukea eikä kirjoittaa: { $technical-details }
error-catalog-invalid-keyword = Avainsana tarvitsee nimen ilman /-merkkiä
error-catalog-damaged = Luettelo on vioittunut: { $technical-details }
error-catalog-invalid-comment = Virheellinen kommentti: { $technical-details }
error-catalog-edits-serialization = Muokkauksia ei voi lukea eikä kirjoittaa: Serialisointivirhe: { $technical-details }
error-catalog-edits-unsupported-edit-version = Muokkauksia ei voi lukea eikä kirjoittaa: Muokkaukset käyttävät muotoversiota { $found }, mutta sovellus tukee enintään versiota { $supported }
error-catalog-edits-unsupported-capture-time-version = Muokkauksia ei voi lukea eikä kirjoittaa: Kuvausajan tiedot käyttävät versiota { $found }, mutta sovellus tukee versiota { $supported }
error-catalog-edits-invalid-capture-time-details = Muokkauksia ei voi lukea eikä kirjoittaa: Virheelliset kuvausajan tiedot: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Mallipohjaa ei voi käyttää: Serialisointivirhe: { $technical-details }
error-template-unsupported-edit-version = Mallipohjaa ei voi käyttää: Muokkaukset käyttävät muotoversiota { $found }, mutta sovellus tukee enintään versiota { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Valokuvan haku epäonnistui: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Suurenna tekoälyllä
print-enlarge-hint = Valokuvat, joissa on vähemmän pikseleitä kuin tulosteessa, saavat uusia yksityiskohtia tämän tietokoneen neuroverkosta, enintään nelinkertaiseen leveyteen asti. Kestää sekunteja valokuvaa kohti näytönohjaimella ja minuutteja ilman sitä. Esikatselu ei näytä tätä
print-enlarge-count = { $count ->
    [one] Suurentaa { $count } valokuvan
   *[other] Suurentaa { $count } valokuvaa
}
print-enlarge-none = Kaikissa valokuvissa on tarpeeksi pikseleitä tähän tulosteeseen
print-progress-photo = Valokuva { $current } / { $total }
print-progress-photo-part = Valokuva { $current } / { $total }, { $percent }%
print-progress-pages = Sivuja valmistellaan
print-cancel = Peruuta
print-cancel-hint = Pysäytä tulostamatta tai tallentamatta tiedostoa
# A button in the status bar. It stops preparing the current print.
print-stop = Pysäytä tulostus
print-stopping = Pysäytetään…
status-print-saved = Tallennettu polkuun { $path }
status-print-sent = Lähetetty tulostimelle { $printer }
status-print-stopped = Tulostus pysäytettiin
error-print = Tulostus epäonnistui: { $technical-details }
error-printer-list = Tulostimien haku epäonnistui: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Tulostusta valmistellaan vielä
closing-print-waiting = Lumenark sulkeutuu tulostuksen jälkeen
closing-print-hint = Jos pysäytät nyt, mitään ei tulosteta eikä tallenneta.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Luettelon varmuuskopiot
backup-content = Varmuuskopio sisältää kirjastosi, kaikki muokkaukset, esiasetukset ja asetukset. Myös tuodut lookit, kamera- ja objektiiviprofiilit, laajennukset ja valitsemasi väriprofiilit, mutta ei itse valokuvia.
backup-file-filter-catalogs = Luettelot
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Joka kerta
    [daily] Kerran päivässä
    [weekly] Kerran viikossa
   *[never] Ei koskaan
}
backup-interval-hint = Vain jos jokin on muuttunut edellisen varmuuskopion jälkeen
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Suljettaessa
    [manual] Manuaalinen
    [before-restore] Ennen palautusta
   *[before-update] Ennen päivitystä
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Look
    [camera-profile] Kameraprofiili
   *[plugin] Laajennus
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Kysy suljettaessa
backup-ask-me = Kysy minulta
backup-and-keep = ja säilytä
backup-keep-hint = Vanhemmat poistetaan, paitsi ne, jotka luot tässä
backup-folder-button = Kansio…
backup-folder-hint = Valitse kansio toiselta levyltä siltä varalta, että tämä vikaantuu
backup-default-folder = Oletus
backup-back-up-now = Varmuuskopioi nyt
backup-no-backups = Tässä kansiossa ei ole varmuuskopioita.
backup-restore-button = Palauta…
backup-restore-from-file = Palauta tiedostosta…
backup-restore-from-file-hint = Esimerkiksi tietokoneen vaihdon jälkeen
backup-restore-page-button = Palauta varmuuskopio…
backup-progress = Varmuuskopioidaan luetteloa…
backup-restoring-progress = Palautetaan luetteloa…
backup-update-progress = Varmuuskopioidaan kirjastoa ennen päivitystä…
backup-status-backed-up = Varmuuskopioitu polkuun { $path }
backup-status-updated = Kirjasto päivitettiin tätä versiota varten. Varmuuskopio on polussa { $path }
backup-close-hub-recovery = Tallenna Hubin palautuskoodi ennen Lumenarkin sulkemista
backup-catalog-restore-hint = Palauta varmuuskopio jatkaaksesi. Vioittunut luettelo säilytetään.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Tämä tiedosto on luettelo itse. Valitse varmuuskopio
    [backup-missing] Varmuuskopio katosi: { $path }
    [damaged-copy] Kopio poikkeaa alkuperäisestä tiedostosta
    [catalog-unsupported-version] Luettelon skeemaversio { $found } on uudempi kuin tuettu versio { $supported }
    [catalog-not-found] Luetteloa ei löytynyt polusta: { $path }
    [catalog-in-use] Luettelo on käytössä
    [catalog-damaged] Luettelo on vioittunut: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Tämä tiedosto on luettelo itse. Valitse varmuuskopio
    [backup-missing] Varmuuskopio katosi: { $path }
    [damaged-copy] Kopio poikkeaa alkuperäisestä tiedostosta
    [catalog-unsupported-version] Luettelon skeemaversio { $found } on uudempi kuin tuettu versio { $supported }
    [catalog-not-found] Luetteloa ei löytynyt polusta: { $path }
    [catalog-in-use] Luettelo on käytössä
    [catalog-damaged] Luettelo on vioittunut: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Luettelon varmuuskopiointi epäonnistui: Tämä tiedosto on luettelo itse. Valitse varmuuskopio
    [backup-missing] Luettelon varmuuskopiointi epäonnistui: Varmuuskopio katosi: { $path }
    [damaged-copy] Luettelon varmuuskopiointi epäonnistui: Kopio poikkeaa alkuperäisestä tiedostosta
    [catalog-unsupported-version] Luettelon varmuuskopiointi epäonnistui: Luettelon skeemaversio { $found } on uudempi kuin tuettu versio { $supported }
    [catalog-not-found] Luettelon varmuuskopiointi epäonnistui: Luetteloa ei löytynyt polusta: { $path }
    [catalog-in-use] Luettelon varmuuskopiointi epäonnistui: Luettelo on käytössä
    [catalog-damaged] Luettelon varmuuskopiointi epäonnistui: Luettelo on vioittunut: { $technical-details }
   *[raw] Luettelon varmuuskopiointi epäonnistui: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Varmuuskopiokansion lukeminen epäonnistui: Tämä tiedosto on luettelo itse. Valitse varmuuskopio
    [backup-missing] Varmuuskopiokansion lukeminen epäonnistui: Varmuuskopio katosi: { $path }
    [damaged-copy] Varmuuskopiokansion lukeminen epäonnistui: Kopio poikkeaa alkuperäisestä tiedostosta
    [catalog-unsupported-version] Varmuuskopiokansion lukeminen epäonnistui: Luettelon skeemaversio { $found } on uudempi kuin tuettu versio { $supported }
    [catalog-not-found] Varmuuskopiokansion lukeminen epäonnistui: Luetteloa ei löytynyt polusta: { $path }
    [catalog-in-use] Varmuuskopiokansion lukeminen epäonnistui: Luettelo on käytössä
    [catalog-damaged] Varmuuskopiokansion lukeminen epäonnistui: Luettelo on vioittunut: { $technical-details }
   *[raw] Varmuuskopiokansion lukeminen epäonnistui: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] Luetteloa ei palautettu: Tämä tiedosto on luettelo itse. Valitse varmuuskopio
    [backup-missing] Luetteloa ei palautettu: Varmuuskopio katosi: { $path }
    [damaged-copy] Luetteloa ei palautettu: Kopio poikkeaa alkuperäisestä tiedostosta
    [catalog-unsupported-version] Luetteloa ei palautettu: Luettelon skeemaversio { $found } on uudempi kuin tuettu versio { $supported }
    [catalog-not-found] Luetteloa ei palautettu: Luetteloa ei löytynyt polusta: { $path }
    [catalog-in-use] Luetteloa ei palautettu: Luettelo on käytössä
    [catalog-damaged] Luetteloa ei palautettu: Luettelo on vioittunut: { $technical-details }
   *[raw] Luetteloa ei palautettu: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Luettelo ei ole käytettävissä, muokkauksia ei tallenneta: Tämä tiedosto on luettelo itse. Valitse varmuuskopio
    [backup-missing] Luettelo ei ole käytettävissä, muokkauksia ei tallenneta: Varmuuskopio katosi: { $path }
    [damaged-copy] Luettelo ei ole käytettävissä, muokkauksia ei tallenneta: Kopio poikkeaa alkuperäisestä tiedostosta
    [catalog-unsupported-version] Luettelo ei ole käytettävissä, muokkauksia ei tallenneta: Luettelon skeemaversio { $found } on uudempi kuin tuettu versio { $supported }
    [catalog-not-found] Luettelo ei ole käytettävissä, muokkauksia ei tallenneta: Luetteloa ei löytynyt polusta: { $path }
    [catalog-in-use] Luettelo ei ole käytettävissä, muokkauksia ei tallenneta: Luettelo on käytössä
    [catalog-damaged] Luettelo ei ole käytettävissä, muokkauksia ei tallenneta: Luettelo on vioittunut: { $technical-details }
   *[raw] Luettelo ei ole käytettävissä, muokkauksia ei tallenneta: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] Luetteloa ei voi avata: Tämä tiedosto on luettelo itse. Valitse varmuuskopio
    [backup-missing] Luetteloa ei voi avata: Varmuuskopio katosi: { $path }
    [damaged-copy] Luetteloa ei voi avata: Kopio poikkeaa alkuperäisestä tiedostosta
    [catalog-unsupported-version] Luetteloa ei voi avata: Luettelon skeemaversio { $found } on uudempi kuin tuettu versio { $supported }
    [catalog-not-found] Luetteloa ei voi avata: Luetteloa ei löytynyt polusta: { $path }
    [catalog-in-use] Luetteloa ei voi avata: Luettelo on käytössä
    [catalog-damaged] Luetteloa ei voi avata: Luettelo on vioittunut: { $technical-details }
   *[raw] Luetteloa ei voi avata: { $technical-details }
}
closing-backup-question = Varmuuskopioidaanko luettelo ennen sulkemista?
closing-backup-accept = Varmuuskopioi ja sulje
closing-backup-without = Sulje ilman varmuuskopiota
closing-backup-failed-title = Luetteloa ei varmuuskopioitu
closing-backup-close-anyway = Sulje silti
closing-export-title = Valokuvia viedään vielä
closing-export-waiting-current = Lumenark sulkeutuu nykyisen valokuvan jälkeen
closing-export-waiting = Lumenark sulkeutuu viennin jälkeen
closing-export-hint = Jos pysäytät nyt, voit jatkaa lopuilla ensi kerralla.
closing-work-finish = Viimeistele ja sulje
closing-work-stop = Pysäytä ja sulje
closing-work-cancel-hint = Älä sulje
updating-failed-title = Kirjastoa ei varmuuskopioitu
updating-warning = Tämän Lumenark-version on päivitettävä kirjastosi. Vanhemmat versiot eivät voi avata sitä sen jälkeen, eikä ilman varmuuskopiota voi palata takaisin.
updating-continue = Päivitä ilman varmuuskopiota
updating-close = Sulje Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Palautetaanko { $name }?
backup-restore-list-question = Palautetaanko varmuuskopio ajankohdalta { $time }?
backup-restore-question-text = Kirjasto ja kaikki muokkaukset palautuvat silloiseen tilaansa. Sen jälkeen tehdyt muutokset menetetään, ellet palauta nyt luotavaa varmuuskopiota. Valokuvatiedostot eivät muutu. Tuontihistoria tyhjennetään, myös keskeneräisistä tuonneista.
backup-restore-accept = Palauta
backup-restore-with-settings = Palauta myös asetukset ja esiasetukset
backup-restore-with-settings-hint = Lisää myös puuttuvat väriprofiilit (ICC). Varmuuskopioiden asetukset säilyvät ennallaan
backup-restore-missing-add-ons = Puuttuvat lookit, kameraprofiilit ja laajennukset lisätään aina.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Luettelo palautettu, mukana { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . Vioittunut säilytetään polussa { $damaged }
}{ $settings-kind ->
    [missing] . Varmuuskopiossa ei ole asetuksia eikä esiasetuksia
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Lisätty { $added ->
        [one] { $added } look, profiili tai laajennus
       *[other] { $added } lookia, profiilia tai laajennusta
    }
}
backup-settings-restore-failed = Asetuksia ja esiasetuksia ei palautettu: { $technical-details }
backup-add-ons-title = Jotkin valokuvat voivat näyttää erilaiselta
backup-add-ons-missing-label = Valokuvat käyttävät näitä, mutta niitä ei ole tällä tietokoneella:
backup-add-ons-missing-help = Tuo lookit ja kameraprofiilit Kehitys-moduulin ”Looks”-osiosta ja asenna laajennukset asetuksissa. Valokuvat säilyttävät muokkauksensa ja näyttävät jälkeenpäin entisiltä.
backup-add-ons-failed-label = Nämä ovat vioittuneet varmuuskopiossa tai niitä ei voitu tallentaa:
backup-add-ons-other-versions-label = Nämä laajennukset on asennettu toiseen versioon, joka säilytettiin:
backup-add-on-failure-look-list = luettelo lookeista
backup-add-on-failure-plugin-disabled-list = luettelo pois käytöstä olevista laajennuksista
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Tekniset tiedot: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] virheellinen arvo
    [out-of-range] tuetun alueen ulkopuolella
    [duplicate-property] päällekkäinen ominaisuus
    [unsupported-process-version] tukematon prosessiversio
    [missing-process-version] prosessiversio puuttuu
    [conflicting-settings] ristiriitaiset asetukset
    [native-graph-present] Lumenarkin oma muokkauskaavio on ensisijainen
    [catalog-conflict] luettelon muokkaukset vaativat erillisen vahvistuksen
   *[unsupported-field] tukematon muokkauskenttä
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } video
   *[other] { $count } videota
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } valokuva
   *[other] { $photos } valokuvaa
} ja { $videos ->
    [one] { $videos } video
   *[other] { $videos } videota
}

# Generic action labels shared by several Library dialogs.
action-save = Tallenna
action-add = Lisää
action-delete = Poista
action-edit = Muokkaa
action-remove = Poista
action-replace = Korvaa
action-rename = Nimeä uudelleen
action-change = Muuta
action-stop = Pysäytä
action-merge = Yhdistä
library-stopping = Pysäytetään…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Kirjaston lukeminen epäonnistui: { $technical-details }
library-error-change = Kirjaston muuttaminen epäonnistui: { $technical-details }
library-status-opening-video = Avataan { $filename } videosoittimeen…
library-status-removed-from-folder = Poistettu kansiosta: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}
library-status-keyword-removed = Avainsana poistettu: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}
library-not-available = Kirjasto ei ole käytettävissä. Voit silti avata yksittäisiä valokuvia.
library-open-photo = Avaa valokuva…
library-no-match = Mikään valokuva ei vastaa suodatinta.
library-no-photos-here = Täällä ei ole valokuvia. Vedä joitakin kansion päälle lisätäksesi ne.
library-empty = Kirjastosi on tyhjä
library-import-photos = Tuo valokuvia…
library-copy-badge = Kopio { $variant }
library-new-feedback-badge = 💬 { $count } uutta
library-missing = Puuttuu
library-open = Avaa
library-export = Vie…
library-export-hint = Vie valitut valokuvat
library-edits-menu = Muokkaukset
library-edits-menu-hint = Kopioi ja liitä muokkauksia, käytä esiasetuksia tai palauta
library-folders-menu = Kansiot
library-change-capture-time = Muuta kuvausaikaa…
library-change-capture-time-hint = Jos kameran kello oli väärässä
library-remove-from-library = Poista kirjastosta…
library-delete-from-disk = ⚠ Poista levyltä…
library-delete-from-disk-hint = Siirrä alkuperäiset, XMP-aputiedostot ja RAW+JPEG-parit käyttöjärjestelmän roskakoriin. Tämä ei ole pelkkä poisto luettelosta
library-open-hint-video = Toista tämä video järjestelmän oletussoittimessa
library-open-hint-awaited = Näytä tämän valokuvan esikatselu
library-open-hint-edit = Muokkaa tätä valokuvaa
library-no-preview = Ei esikatselua
library-missing-codec-heic = { $os ->
    [linux] HEIC-valokuvat tarvitsevat libheif-kirjaston HEVC-dekooderilla. Fedorassa asenna libheif-freeworld RPM Fusionista, Ubuntussa ja Debianissa libheif1 ja libheif-plugin-libde265. Käynnistä sitten sovellus uudelleen
    [windows] HEIC-valokuvat tarvitsevat Microsoft Storen laajennukset ”HEIF Image Extensions” ja ”HEVC Video Extensions”. Käynnistä sitten sovellus uudelleen
    [macos] HEIC-valokuvat tarvitsevat järjestelmän HEVC-dekooderin. Käynnistä sitten sovellus uudelleen
   *[other] HEIC-valokuvia ei voi avata tässä järjestelmässä
}
library-missing-codec-avif = { $os ->
    [linux] AVIF-valokuvat tarvitsevat libheif-kirjaston AV1-dekooderilla. Asenna libheif ja sen AV1-dekooderilaajennus (pakettien nimet vaihtelevat jakeluittain). Käynnistä sitten sovellus uudelleen
    [windows] AVIF-valokuvat tarvitsevat asennetun libheif-kirjaston AV1-dekooderilla. Käynnistä sitten sovellus uudelleen
    [macos] AVIF-valokuvat tarvitsevat asennetun libheif-kirjaston AV1-dekooderilla. Käynnistä sitten sovellus uudelleen
   *[other] AVIF-valokuvat tarvitsevat asennetun libheif-kirjaston AV1-dekooderilla. Käynnistä sitten sovellus uudelleen
}
library-missing-codec-jxl = { $os ->
    [linux] JPEG XL -valokuvat tarvitsevat libjxl-kirjaston. Fedorassa asenna libjxl, Ubuntussa ja Debianissa libjxl0.7 tai libjxl0.11. Käynnistä sitten sovellus uudelleen
    [windows] JPEG XL -valokuvat tarvitsevat libjxl-kirjaston. Asenna JPEG XL -kirjasto käyttöjärjestelmääsi, esimerkiksi Homebrew'llä macOS:ssä. Käynnistä sitten sovellus uudelleen
    [macos] JPEG XL -valokuvat tarvitsevat libjxl-kirjaston. Asenna JPEG XL -kirjasto käyttöjärjestelmääsi, esimerkiksi Homebrew'llä macOS:ssä. Käynnistä sitten sovellus uudelleen
   *[other] JPEG XL -valokuvat tarvitsevat libjxl-kirjaston. Asenna JPEG XL -kirjasto käyttöjärjestelmääsi, esimerkiksi Homebrew'llä macOS:ssä. Käynnistä sitten sovellus uudelleen
}
library-missing-codec-webp-decode = { $os ->
    [linux] WebP-valokuvat tarvitsevat libwebp-kirjaston. Fedorassa asenna libwebp, Ubuntussa ja Debianissa libwebp7. Käynnistä sitten sovellus uudelleen
    [windows] WebP-valokuvat tarvitsevat libwebp-kirjaston. Asenna WebP-kirjasto käyttöjärjestelmääsi, esimerkiksi Homebrew'llä macOS:ssä. Käynnistä sitten sovellus uudelleen
    [macos] WebP-valokuvat tarvitsevat libwebp-kirjaston. Asenna WebP-kirjasto käyttöjärjestelmääsi, esimerkiksi Homebrew'llä macOS:ssä. Käynnistä sitten sovellus uudelleen
   *[other] WebP-valokuvat tarvitsevat libwebp-kirjaston. Asenna WebP-kirjasto käyttöjärjestelmääsi, esimerkiksi Homebrew'llä macOS:ssä. Käynnistä sitten sovellus uudelleen
}
library-missing-codec-webp-export = { $os ->
    [linux] WebP-vienti tarvitsee libwebp- ja libwebpmux-kirjastot. Fedorassa asenna libwebp, Ubuntussa ja Debianissa libwebp7 ja libwebpmux3. Käynnistä sitten sovellus uudelleen
    [windows] WebP-vienti tarvitsee libwebp- ja libwebpmux-kirjastot. Asenna molemmat WebP-kirjastot käyttöjärjestelmääsi, esimerkiksi Homebrew'llä macOS:ssä. Käynnistä sitten sovellus uudelleen
    [macos] WebP-vienti tarvitsee libwebp- ja libwebpmux-kirjastot. Asenna molemmat WebP-kirjastot käyttöjärjestelmääsi, esimerkiksi Homebrew'llä macOS:ssä. Käynnistä sitten sovellus uudelleen
   *[other] WebP-vienti tarvitsee libwebp- ja libwebpmux-kirjastot. Asenna molemmat WebP-kirjastot käyttöjärjestelmääsi, esimerkiksi Homebrew'llä macOS:ssä. Käynnistä sitten sovellus uudelleen
}
library-not-for-videos = Tämä toimii vain valokuvilla. Kaksoisnapsauta videota toistaaksesi sen
library-back-to-grid = Takaisin ruudukkoon (Esc)
library-no-reference-photo = Ei vertailukuvaa
library-loading = Ladataan…
library-reference = Vertailu
library-candidate = Ehdokas
library-previous-candidate = Edellinen ehdokas (vasen nuolinäppäin)
library-next-candidate = Seuraava ehdokas (oikea nuolinäppäin)
library-right-filename = Oikea: { $filename }
library-no-photo-selected = Ei valittua valokuvaa
library-back-to-grid-button = Takaisin ruudukkoon
library-previous-photo = Edellinen valokuva (vasen nuolinäppäin)
library-next-photo = Seuraava valokuva (oikea nuolinäppäin)
library-position-of = { $position } / { $total }
library-grid = Ruudukko
library-error-compare-preview = Vertailuesikatselun päivittäminen epäonnistui: { $technical-details }
library-error-preview-update = Esikatselun päivittäminen epäonnistui: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Valvo kansiota…
library-watch-folder-hint = Tuo uudet valokuvat heti, kun ne ilmestyvät kansioon, esimerkiksi kuvattaessa liitetyllä kameralla
library-find-similar = Etsi samankaltaisia valokuvia…
library-find-similar-hint = Vertaa nyt näytettävien valokuvien ulkonäköä, esimerkiksi pienempien kopioiden löytämiseksi. Tämä lukee jokaisen valokuvan kerran, mikä voi kestää kauan, mutta mikään ei muutu ennen kuin päätät
library-all-photos = Kaikki valokuvat
library-unsorted = Ei kansiossa
library-projects = Projektit
library-folders = Kansiot
library-keywords = Avainsanat
library-projects-empty = Luo projekti ryhmitelläksesi töitä.
library-folders-empty = Luo kansio ja vedä sitten valokuvia sen päälle.
library-keywords-empty = Valitse valokuvia, joille lisäät avainsanoja.
library-project-settings-title = Projektin asetukset
library-default-develop-preset = Oletuskehitysesiasetus
library-default-develop-preset-hint = Käytetään, kun muokkaamaton valokuva avataan tässä projektissa
library-export-preset = Vientiesiasetus
library-export-preset-hint = Käytetään, kun tämän projektin valokuvia viedään
library-project-disk-folder = Kansio levyllä
library-project-disk-folder-hint = Tämän projektin tiedostoille, kuten uusille valokuville ja vienneille. Olemassa olevat tiedostot pysyvät paikoillaan
library-project-disk-folder-none = Ei mitään. Valitse kansio tai anna sen polku
library-project-disk-folder-note = Se sisältää vain tiedostoja. Muokkaukset, arvostelut ja avainsanat pysyvät kirjastossa, joten kansion kopio ei sisällä niitä.
library-project-originals-name = Alikansio uusille valokuville
library-project-exports-name = Alikansio vienneille
library-project-folder-used = Tämä kansio kuuluu projektiin ”{ $project }”, on sen kansion sisällä tai sisältää sen. Valitse toinen.
library-project-folder-names = Alikansioilla on oltava kaksi eri nimeä ilman merkkejä kuten / tai :
library-project-folder-missing = Tätä kansiota ja sen sisältämää kansiota ei ole olemassa, tai niiden asema ei ole kytketty.
library-project-folder-relative = Anna kansion koko polku.
library-project-folder-on-camera = Tämä kansio on kamerassa tai muistikortilla. Valitse kansio tältä tietokoneelta tai toiselta asemalta.
library-project-folder-failed = Kansiota ei voitu luoda: { $technical-details }
library-project-folder-lost = Tämän projektin kansiota ei ole. Sen asema ei ehkä ole kytketty. Jos se on siirretty tai nimetty uudelleen, valitse sen uusi paikka ja tallenna: samansisältöiset valokuvat löytyvät sieltä uudelleen.
library-project-all-inside = Kaikki tämän projektin valokuvat on tallennettu siihen
library-project-elsewhere = { $count } / { $total } valokuvaa on tallennettu muualle
library-show-them = Näytä ne
library-only-elsewhere = Näytetään vain valokuvat projektin levykansion ulkopuolelta
library-show-all-again = Näytä kaikki
library-status-already-in = Jo kohteessa { $name }
library-status-added-to = Lisätty { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} kohteeseen { $name }
library-delete-smart-folder-title = Poistetaanko älykansio { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] Kaikki valokuvat jäävät kirjastoon. Sitä ei enää synkronoida tänne, mutta se säilyy Hubissa ja muilla tietokoneilla. Voit kumota tämän, kunnes suljet Lumenarkin.
   *[no] Kaikki valokuvat jäävät kirjastoon. Voit kumota tämän, kunnes suljet Lumenarkin.
}
library-delete-folder-title = Poistetaanko kansio { $name }?
library-delete-folder-text = { $shared ->
    [yes] Myös sen alikansiot poistetaan. Kaikki valokuvat jäävät kirjastoon. Sitä ei enää synkronoida tänne, mutta se säilyy Hubissa ja muilla tietokoneilla. Voit kumota tämän, kunnes suljet Lumenarkin.
   *[no] Myös sen alikansiot poistetaan. Kaikki valokuvat jäävät kirjastoon. Voit kumota tämän, kunnes suljet Lumenarkin.
}
library-delete-keyword-title = Poistetaanko avainsana { $name }?
library-delete-keyword-text = Se poistetaan kaikista valokuvista yhdessä sen sisällä olevien avainsanojen kanssa. Valokuvat jäävät kirjastoon. Voit kumota tämän, kunnes suljet Lumenarkin.
library-folders-hint = Kansiot ovat olemassa vain Lumenarkissa. Valokuva voi olla useassa niistä, eikä sen tiedostoa siirretä koskaan
library-keywords-hint = Valokuva, jolla on avainsana, löytyy myös sen ympärillä olevien avainsanojen avulla
library-header-menu-hint = Muuta alla olevaa valintaa
library-header-menu-disabled-hint = Valitse ensin jotakin alta
library-new-folder-hint = Uusi kansio
library-new-keyword-hint = Uusi avainsana
library-shared-project-locked = Et voi muuttaa tätä jaettua projektia
library-shared-project-menu = Jaettu projekti…
library-invite-members = Kutsu ja jäsenet…
library-members = Jäsenet…
library-sync-now = Synkronoi nyt
library-stop-sharing = Lopeta jakaminen…
library-leave = Poistu…
library-share = Jaa…
library-edit-rule = Muokkaa sääntöä
library-project-settings-menu = Projektin asetukset…
library-import-into-folder = Tuo kansioon…
library-new-subfolder = Uusi alikansio
library-new-keyword-inside = Uusi avainsana sen sisään
library-move-to = Siirrä kohteeseen
library-top-level = Ylin taso
library-merge-into = Yhdistä kohteeseen
library-merge-into-hint = Korvaa tämä avainsana toisella kaikissa valokuvissa
library-delete-menu = Poista…
library-none-choice = — ei mitään —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Hae
library-at-least = Vähintään
library-flag-picks = Poimitut
library-flag-none = Ei lippua
library-flag-rejects = Hylätyt
library-flag-pick = Poimi
library-flag-reject = Hylkää
library-date-from = Alkaen
library-date-to = asti
library-any-time = Milloin tahansa
library-last-days = Viimeiset { $days } päivää
library-any-camera = Mikä kamera tahansa
library-any-lens = Mikä objektiivi tahansa
library-selected-cameras = { $count } kameraa
library-selected-lenses = { $count } objektiivia
library-clear-filter = Tyhjennä suodatin
library-shown-selected = { $shown } / { $total } näytetty, { $selected } valittu
library-select-all = Valitse kaikki
library-select-none = Poista valinta
library-save-as-smart-folder = Tallenna älykansiona
library-save-as-smart-folder-hint = Kansio, joka sisältää aina nyt näkyvät valokuvat ja uudet, jotka täsmäävät
library-rule-of = { $name }:n sääntö:
library-rule-hint = Valitse vasemmalta kansio tai avainsana ja ylhäältä suodatin.
library-save-rule = Tallenna sääntö
library-save-rule-disabled-hint = Älykansio ei voi perustua toiseen älykansioon
library-match-all = Kaikki
library-match-all-hint = Kaikkien ehtojen on täytyttävä (JA)
library-match-any = Mikä tahansa
library-match-any-hint = Vähintään yhden ehdon on täytyttävä (TAI)
library-photo-size-hint = Valokuvien koko
library-second-window-hint = Näytä valittu valokuva suurena toisella näytöllä
library-second-window = Toinen ikkuna
library-focus-mode-hint = Näytä vain valokuva ilman paneeleja
library-focus-mode = Fokustila
library-select-photo-first = Valitse ensin valokuva
library-compare = Vertaa
library-compare-hint = Vertaa kahta valokuvaa vierekkäin
library-loupe = Suurennuslasi
library-loupe-hint = Näytä valittu valokuva suurena
library-grid-hint = Näytä valokuvat pieninä
library-date-hint = Vuosi-kuukausi-päivä
library-color-label = { $color ->
    [red] Punainen
    [orange] Oranssi
    [yellow] Keltainen
    [green] Vihreä
    [blue] Sininen
    [purple] Violetti
   *[magenta] Magenta
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Valitse valokuva arvostellaksesi sen tai lisätäksesi sen kansioihin.
library-double-click-hint = Kaksoisnapsauta valokuvaa muokataksesi sitä tai videota toistaaksesi sen.
library-edits-menu-button = Muokkaukset ⏷
library-folders-menu-button = Kansiot ⏷
library-shared-no-edit = Et voi muokata joitakin näistä jaettujen projektien valokuvista.
library-suggest-keywords = Ehdota avainsanoja
library-suggest-keywords-hint = Anna tekoälyn löytää avainsanoja valituille valokuville
library-file-missing = Tiedosto puuttuu
library-file = Tiedosto
library-jpeg = JPEG
library-taken = Kuvattu
library-size = Koko
# An example of a keyword below another one.
library-keyword-example-hint = Paikat/Italia
library-keyword-remove-hint = { $path }{ "\u000A" }Napsauta poistaaksesi
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Uusi kansio
library-remove-from-folder = Poista tästä kansiosta
library-remove-from-folder-hint = Valokuva jää kirjastoon ja muihin kansioihinsa

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Muuta kuvausaika seuraaville: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}
library-capture-time-originals-stay = Alkuperäiset tiedostot pysyvät ennallaan.
library-capture-time-local-unchanged = Paikalliset päivämäärä- ja aika-arvot pysyvät ennallaan.
library-unknown = Tuntematon
library-new-utc-offset = Uusi UTC-siirtymä: { $offset }
library-capture-time-restore-original = Palauta tiedoston alkuperäinen arvo siirtymineen ja vyöhykkeineen.
library-capture-time-offset-error = Anna siirtymä, esimerkiksi +02:00 tai -05:30, tai jätä kenttä tyhjäksi
library-capture-time-exact-error = Anna päivämäärä ja kellonaika, esimerkiksi 2025-12-31 18:30:00
library-reset-to-original = Palauta alkuperäiseen
library-move-by-amount = Siirrä tietty määrä
library-move-by-amount-hint = Esimerkiksi matkan jälkeen, jolla aikavyöhyke oli väärä
library-later = Myöhemmin
library-earlier = Aiemmin
library-days = Päivää
library-hours = Tuntia
library-minutes = Minuuttia
library-seconds = Sekuntia
library-exact-time-of-photo = Anna valokuvan tarkka aika
library-exact-time-hint = Esimerkiksi valokuvassa näkyvän kellon tai toisen kameran mukaan
library-others-move-same = Muut siirtyvät saman verran.
library-year-month-day-hours-minutes = Vuosi-kuukausi-päivä tunnit:minuutit
library-change-utc-offset = Muuta UTC-siirtymää
library-change-utc-offset-hint = Esimerkiksi +02:00 tai -05:30. Nimettyjä vyöhykkeitä ei muunneta.
library-offset-empty-hint = Jätä tyhjäksi, jos siirtymä on tuntematon. Paikalliset ajat pysyvät ennallaan.
library-same-offset-all = Sama siirtymä otetaan käyttöön kaikissa valituissa valokuvissa.
library-previous-photo-hint = Edellinen valokuva
library-next-photo-hint = Seuraava valokuva
library-photo = Valokuva
library-now = Nyt
library-new = Uusi
library-stays-as-it-is = Pysyy ennallaan
library-and-more = Ja { $count } lisää
library-no-time-to-change = Ei muutettavaa aikaa, joten ne pysyvät ennallaan: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}
library-status-capture-time-changed = Kuvausaika muutettu: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}
library-status-capture-time-offset-changed = Kuvausajan siirtymä muutettu: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}
library-status-capture-time-reset = Kuvausaika palautettu: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}

# The capture-time description is one complete message: the catalog controls
# the wording, punctuation, separators, and order. { $time }, { $offset }, and
# { $zone } are raw formatted values and stay verbatim; { $suffix-kind } and
# { $provenance-kind } are stable select keys computed from the actual optional
# values, never display text. EXIF and XMP are raw technical tokens.
library-capture-time-description = { $suffix-kind ->
    [none] { $time }
    [offset] { $time } — { $offset }
    [zone] { $time } — { $zone }
    [offset-zone] { $time } — { $offset }, { $zone }
    [provenance] { $time } — { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] arvioitu tiedoston muokkausajankohdasta
        [edited] muokattu
       *[legacy] aiemmasta versiosta
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] arvioitu tiedoston muokkausajankohdasta
        [edited] muokattu
       *[legacy] aiemmasta versiosta
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] arvioitu tiedoston muokkausajankohdasta
        [edited] muokattu
       *[legacy] aiemmasta versiosta
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] arvioitu tiedoston muokkausajankohdasta
        [edited] muokattu
       *[legacy] aiemmasta versiosta
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Kommentit
library-comments-multiple = Kommentteja muokataan yksi valokuva kerrallaan. Valitse yksi valokuva lukeaksesi ja kirjoittaaksesi sen kommentit.
library-comments-video = Videoissa ei ole kommentteja tässä versiossa.
library-no-comments-yet = Ei vielä kommentteja.
library-comment-signed-hint = Uudet kommentit allekirjoitetaan nimellä “{ $author }”. Vaihda nimi yhteistyöasetuksissa.
library-write-comment = Kirjoita kommentti
library-delete-comment-question = Poistetaanko tämä kommentti?
library-status-comment-added = Kommentti lisätty
library-status-comment-saved = Kommentti tallennettu
library-status-comment-deleted = Kommentti poistettu

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Otsikko
    [caption] Kuvateksti
    [creator] Tekijä
   *[copyright] Tekijänoikeudet
}
library-description-field-in-text = { $field ->
    [title] otsikko
    [caption] kuvateksti
    [creator] tekijä
   *[copyright] tekijänoikeudet
}
library-gps-location-in-text = GPS-sijainti
library-custom-field = Mukautettu kenttä
library-custom-field-in-text = “{ $name }”
library-remove-field-hint = Poista { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Otsikko
        [caption] Kuvateksti
        [creator] Tekijä
        [location] GPS
       *[copyright] Tekijänoikeudet
    }
    [custom] { $name }
   *[custom-missing] Mukautettu kenttä
} muutettu: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}
library-remove-field-question = Poistetaanko { $field } seuraavista: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}?
library-replace-field-question = Korvataanko { $field } seuraavista: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}?
library-description-question-text = Osalla niistä on jo sellainen.
library-fill-creator-copyright = Täytä tekijä ja tekijänoikeudet
library-fill-creator-copyright-hint = Käytä asetusten tekstejä kohdissa, joista ne puuttuvat
library-status-creator-copyright-changed = Tekijä ja tekijänoikeudet: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} muutettu
library-custom-fields-button = Mukautetut kentät…
library-custom-fields-hint = Lisää kenttiä muille tiedoille, kuten asiakas tai työnumero
library-fill-in-menu = Täytä ⏷
library-fill-in-hint = Käytä mallia mukautetuille kentille, joilla ei vielä ole arvoa
library-status-template-nothing = { $name }: ei ollut mitään täytettävää
library-status-template-changed = { $name }: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} muutettu
library-error-gps-location = Tämä ei ole GPS-sijainti: käytä asteita, esimerkiksi 48.505, 2.26
library-different-values = Eriävät arvot
library-location-hint = Esimerkiksi 48.505, 2.26
library-error-find-photos-without-metadata = Metatiedottomien valokuvien etsiminen epäonnistui: { $technical-details }
library-error-read-photos-metadata = Valokuvien metatietojen lukeminen epäonnistui: { $technical-details }
library-template-added-hint = Lisätään tuotuihin valokuviin, joilla ei ole tekijää tai tekijänoikeutta.
library-your-name-hint = Nimesi
library-copyright-hint = © { "{year}" } Nimesi
library-year-hint = { "{year}" } on vuosi, jolloin valokuva on otettu.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Yhdistä HDR:ksi…
library-merge-to-hdr-hint = Tekee yhden valokuvan saman kohteen RAW-valokuvista, joilla on eri valotukset. Siinä on yksityiskohtia vaaleissa ja tummissa osissa, ja sitä voi muokata kuten RAW-valokuvaa
library-merge-to-panorama = Yhdistä panoraamaksi…
library-merge-to-panorama-hint = Tekee yhden leveän valokuvan päällekkäin menevistä RAW-valokuvista. Sitä voi muokata kuten RAW-valokuvaa
library-status-merge-wait = Odota, kunnes muut valokuvat on yhdistetty
library-status-merge-select-two = Valitse vähintään kaksi eri valokuvaa
library-merge-title = Yhdistä { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} { $kind ->
    [hdr] HDR:ksi
   *[panorama] panoraamaksi
}
library-merge-saved-as = Se tallennetaan DNG-tiedostona valokuvien viereen. Ne pysyvät ennallaan.
library-merge-problem-raw-only = Vain RAW-valokuvia voidaan yhdistää
library-merge-problem-too-many = Valitse enintään { $max } valokuvaa
library-merge-problem-cameras = Valokuvat ovat peräisin eri kameroista
library-status-merging = Yhdistetään valokuvia…
library-status-merging-stopped = Yhdistäminen pysäytettiin
library-error-merge = Valokuvien yhdistäminen epäonnistui: { $technical-details }
library-merge-progress = Valokuvien yhdistäminen
library-hdr-description = Uusi valokuva näyttää keskitason valotuksella otetulta, mutta siinä säilyvät yksityiskohdat vaaleissa ja tummissa osissa. Saat ne näkyviin kehitysmoduulissa alentamalla valotusta ja lisäämällä varjoja.
library-hdr-align = Kohdista valokuvat
library-hdr-align-hint = Valokuville, jotka on otettu ilman jalustaa
library-hdr-remove-movement = Poista liike
library-hdr-remove-movement-hint = Käyttää vain yhtä valokuvaa, jossa jotakin liikkui, esimerkiksi ihmisiä tai lehtiä
library-panorama-description = Valokuvien on mentävä päällekkäin, mieluiten kolmanneksen verran, ja ne on otettava samasta paikasta. Niiden järjestyksellä ei ole väliä.
library-projection = Projektio
library-projection-name = { $projection ->
    [automatic] Automaattinen
    [perspective] Perspektiivi
    [cylinder] Sylinteri
   *[sphere] Pallo
}
library-projection-hint = { $projection ->
    [automatic] Valitsee projektion sen mukaan, mitä valokuvat näyttävät
    [perspective] Kaikki suorat viivat pysyvät suorina. Kapeille näkymille
    [cylinder] Pystysuorat viivat pysyvät suorina. Leveille näkymille
   *[sphere] Näkymille, jotka ovat leveät ja korkeat, aina koko ympäristöön asti
}
library-panorama-crop = Rajaa tyhjät reunat
library-panorama-crop-hint = Panoraaman reunat eivät ole suorat. Ilman tätä sen ympärillä olevat osat ovat mustat
library-status-merged = Yhdistetty nimellä { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } valokuva
       *[other] { $not-aligned } valokuvaa
    } ei voitu kohdistaa
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Etsi puuttuva tiedosto…
library-find-missing-file-hint = Valitse, missä tiedosto nyt on. Myös muut samalla tavalla siirretyt puuttuvat valokuvat löytyvät
library-search-folder-button = Etsi kansiosta puuttuvia tiedostoja…
library-search-folder-hint = Etsii kirjaston kaikki puuttuvat tiedostot kansiosta ja sen alikansioista nimen ja sisällön perusteella
library-missing-files = Puuttuvat tiedostot: { $count }
library-missing-files-hint = Niiden tiedostot on siirretty, nimetty uudelleen tai poistettu, tai niiden levy ei ole kytkettynä
library-show-only-these = Näytä vain nämä
library-status-wait-search-import = Odota, kunnes nykyinen haku tai tuonti on valmis
library-status-looking-for-missing = Etsitään puuttuvia tiedostoja…
library-error-check-files = Tiedostojen tarkistaminen epäonnistui: { $technical-details }
library-error-no-file-found = Yhtään tiedostoa ei löytynyt uudelleen: { $technical-details }
library-stop-search = Pysäytä haku
library-progress-of = { $done } / { $total }
library-status-search-result = { $state ->
    [stopped] Haku pysäytetty
   *[finished] Haku valmis
}: { $found ->
    [one] { $found } valokuva
   *[other] { $found } valokuvaa
} löytyi uudelleen{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } RAW-valokuvien JPEG-tiedostoa
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } puuttuu edelleen
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } ei voitu lukea
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Etsi { $name }
library-search-folder-dialog-title = Etsi kansiosta puuttuvia tiedostoja

# Library RAW+JPEG pairs.
library-combine-pairs = Yhdistä RAW ja JPEG
library-combine-pairs-hint = Valitut saman nimiset RAW- ja JPEG- tai HEIC-valokuvat tulevat yhdeksi valokuvaksi, jos ne ovat samassa kansiossa tai otettu samaan aikaan. Tiedostot pysyvät paikoillaan
library-separate-pairs = Erota RAW ja JPEG
library-separate-pairs-hint = JPEG:stä tulee oma valokuvansa samoilla metatiedoilla mutta ilman muokkauksia
library-error-find-pairs = RAW- ja JPEG-parien etsiminen epäonnistui: { $technical-details }
library-status-pairs-not-combined-copies = Ei yhdistetty, koska JPEG:llä on virtuaalikopioita. Poista ne ensin
library-status-pairs-none-selected = Valittuna ei ole saman nimisiä RAW- ja JPEG-valokuvia
library-status-pairs-combined = RAW ja JPEG yhdistetty: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}
library-error-combine-pairs = RAW:n ja JPEG:n yhdistäminen epäonnistui: { $technical-details }
library-pair-question-title = Yhdistetäänkö RAW ja JPEG seuraavista: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}?
library-pair-question-text = RAW-valokuvalla ja JPEG-valokuvalla on eri arvostelut, väritunnisteet, liput tai tekstit, tai JPEG:llä on muokkauksia. Mitkä haluat säilyttää? Molempien avainsanat ja kansiot säilyvät.
action-combine = Yhdistä
library-pair-raw-choice = RAW-valokuvan tiedot
library-pair-raw-hint = JPEG-valokuvan muokkaukset poistetaan. Tätä ei voi kumota.
library-pair-jpeg-choice = JPEG-valokuvan tiedot
library-pair-jpeg-hint = Jos sillä on muokkauksia, ne korvaavat RAW-valokuvan muokkaukset, jotka jäävät historiaan. Ne voivat näyttää erilaisilta RAW-valokuvassa.
library-error-separate-pairs = RAW:n ja JPEG:n erottaminen epäonnistui: { $technical-details }
library-status-pairs-separated = RAW ja JPEG erotettu: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } epäonnistui
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Etsitään samankaltaisia valokuvia…
library-error-find-similar = Samankaltaisten valokuvien etsiminen epäonnistui: { $technical-details }
library-similar-photos-button = Samankaltaiset valokuvat: { $count ->
    [one] { $count } ryhmä
   *[other] { $count } ryhmää
}…
library-show-kept-button = Näytä { $count ->
    [one] { $count } aiemmin säilytetty valokuva
   *[other] { $count } aiemmin säilytettyä valokuvaa
}…
library-show-kept-hint = Päätä uudelleen samankaltaisista valokuvista, jotka halusit säilyttää
library-similar-stop-hint = Jo verrattuja valokuvia ei lueta uudelleen seuraavalla kerralla
library-similar-progress-hint = Samankaltaisten valokuvien etsiminen
library-status-similar-found = { $state ->
    [stopped] Samankaltaisten valokuvien haku pysäytetty. Seuraava jatkaa siitä
    [no-new] Ei uusia samankaltaisia valokuvia seuraavista: { $count ->
        [one] { $count } valokuva
       *[other] { $count } valokuvaa
    }
    [none] Ei samankaltaisia valokuvia seuraavista: { $count ->
        [one] { $count } valokuva
       *[other] { $count } valokuvaa
    }
   *[found] { $groups ->
        [one] { $groups } ryhmä
       *[other] { $groups } ryhmää
    } samankaltaisia valokuvia seuraavista: { $count ->
        [one] { $count } valokuva
       *[other] { $count } valokuvaa
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } aiemmin säilytetty
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } ei voitu verrata
}
library-similar-choice-name = { $choice ->
    [skip] Poista
    [replace] Korvaa
   *[keep-both] Säilytä molemmat
}
library-similar-choice-description = { $choice ->
    [skip] Säilytä vain vasemmanpuoleinen valokuva
    [replace] Oikean valokuvan tiedosto, vasemman muokkaukset
   *[keep-both] Molemmat jäävät, eikä niitä löydetä enää yhdessä
}
library-similar-choice-key-hint = { $choice ->
    [skip] Oikeanpuoleinen valokuva poistetaan kirjastosta, kun otat valinnan käyttöön.
    [replace] Vasemman valokuvan tiedot säilyvät paitsi tiedosto. Oikeanpuoleinen kohde poistetaan omine muokkauksineen. Aiempi tiedosto jää levylle.
   *[keep-both] Kunnes toinen niistä saa toisen tiedoston.
} Myös näppäin { $number }
library-similar-choice-disabled-hint = RAW-tiedosto ja toinen muoto eivät voi korvata toisiaan, eikä myöskään valokuvia, jotka koostuvat RAW- ja JPEG-tiedostosta
library-similar-kept-before = Aiemmin säilytetty
library-similar-undecided = Päättämätön
library-similar-stays = Pysyy
library-similar-similar = Samankaltainen
library-similar-better-hint = Se jää vasemman valokuvan tilalle, ja päätät siitä myöhemmin
library-similar-remove-rest = Poista loput
library-similar-remove-rest-hint = Poista kaikki tämän ryhmän valokuvat, joista et ole päättänyt. Mitään ei tapahdu, ennen kuin käytät valintasi
library-similar-measuring = Verrataan terävyyttä…
library-similar-undecided-count = { $count } päättämätöntä
library-similar-apply = Käytä valinnat
library-similar-apply-confirm = Käytä valinnat…
library-similar-apply-disabled-hint = Valintoja ei ole vielä. Päättämättömät valokuvat jäävät
library-similar-decisions-summary = Poista: { $removed } · Korvaa: { $replaced } · Säilytä: { $kept }
library-status-similar-applied = Samankaltaiset valokuvat: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } korvattu
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } poistettu
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } säilytetty
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } valokuva käyttää toista tiedostoa
       *[other] { $replaced } valokuvaa käyttävät toista tiedostoa
    } ja muokkaukset säilyvät.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } valokuva poistetaan
       *[other] { $removed } valokuvaa poistetaan
    } virtuaalikopioineen, muokkauksineen, arvosteluineen ja avainsanoineen.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } valokuva säilytetään
       *[other] { $kept } valokuvaa säilytetään
    } eikä samankaltaisuuksia enää löydy.
}
library-similar-close-question = Sulje käyttämättä { $count ->
    [one] { $count } valintaa
   *[other] { $count } valintaa
}?
library-similar-close-text = Kaikki valokuvat jäävät ennalleen.
action-close = Sulje
library-similar-apply-question = Käytä { $count ->
    [one] { $count } valinta
   *[other] { $count } valintaa
}?
action-apply = Käytä
library-similar-undo-hint = Voit kumota tämän, kunnes suljet Lumenarkin.
library-similar-undo-hover-hint = Voit kumota tämän, kunnes suljet Lumenarkin
library-similar-show-kept-button = Näytä { $count } aiemmin säilytettyä…
library-similar-show-kept-hint = Hae uudelleen, mukana myös samankaltaiset valokuvat, jotka halusit säilyttää
library-similar-keep-files = Säilytä poistetut tiedostot levyllä
library-similar-trash-files = Siirrä poistetut tiedostot roskakoriin
library-similar-trash-warning = ⚠ Alkuperäistiedostot, XMP-aputiedostot ja RAW-valokuvien JPEG-tiedostot poistuvat kansioistaan. Tätä ei voi kumota, eikä kirjaston aiempia muutoksia voi sen jälkeen kumota
library-status-similar-wait-loaded = Odota, kunnes molemmat valokuvat on ladattu, ja yritä sitten uudelleen
library-error-similar-save-edits = Mikään ei muuttunut, koska muokkausten tallentaminen epäonnistui: { $technical-details }
library-similar-all-photos = Kaikki valokuvat
library-similar-all-photos-hint = Takaisin kaikkiin valokuviin (Esc)
library-similar-group-of = Ryhmä { $group } / { $groups }, { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}
library-similar-identical = Tiedostot ovat identtiset
library-similar-look-alike = Ne näyttävät samankaltaisilta. Kyseessä voi olla kopio tai toinen valokuva samasta kohteesta
library-similar-not-compared = Ei verrattu: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}
library-similar-missing-files = Puuttuvat tiedostot: { $count }
library-similar-not-read = Ei luettu
library-similar-apply-first = Käytä valintasi ensin
library-similar-video = Video

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Kumoa
library-redo = Tee uudelleen
library-undo-hint = { $travel ->
    [undo] Kumoa
   *[redo] Tee uudelleen
}: { $step ->
    [add-to-folder] Kansioon lisääminen
    [remove-from-folder] Kansiosta poistaminen
    [create-folder] Kansion luominen
    [create-smart-folder] Älykansion luominen
    [create-project] Projektin luominen
    [project-settings] Projektin asetukset
    [change-smart-folder] Älykansion muuttaminen
    [move-folder] Kansion siirtäminen
    [rename-folder] Kansion uudelleennimeäminen
    [delete-folder] Kansion poistaminen
    [add-keyword] Avainsanan lisääminen
    [create-keyword] Avainsanan luominen
    [remove-keyword] Avainsanan poistaminen valokuvista
    [rename-keyword] Avainsanan uudelleennimeäminen
    [move-keyword] Avainsanan siirtäminen
    [merge-keywords] Avainsanojen yhdistäminen
    [delete-keyword] Avainsanan poistaminen
    [custom-field] Mukautettu kenttä
    [metadata-template] Metatietopohja
    [remove-from-library] Kirjastosta poistaminen
    [resolve-similar] Samankaltaisista valokuvista päättäminen
    [rating] Arvostelu
    [label] Väritunniste
    [flag] Lippu
    [title] Otsikko
    [caption] Kuvateksti
    [creator] Tekijä
    [copyright] Tekijänoikeudet
    [location] Sijainti
    [creator-and-copyright] Tekijä ja tekijänoikeudet
    [capture-time] Kuvausaika
    [capture-time-offset] Kuvausajan siirtymä
    [import] Tuonti
   *[reset-capture-time] Kuvausajan palautus
}
library-nothing-to-undo = { $travel ->
    [undo] Ei kumottavaa
   *[redo] Ei uudelleen tehtävää
}
library-status-nothing-to-travel = { $travel ->
    [undo] Kirjastossa ei ole kumottavaa
   *[redo] Kirjastossa ei ole uudelleen tehtävää
}
library-status-travel = { $verb ->
    [undo] Kumottu
   *[redo] Tehty uudelleen
}: { $step ->
    [add-to-folder] Kansioon lisääminen
    [remove-from-folder] Kansiosta poistaminen
    [create-folder] Kansion luominen
    [create-smart-folder] Älykansion luominen
    [create-project] Projektin luominen
    [project-settings] Projektin asetukset
    [change-smart-folder] Älykansion muuttaminen
    [move-folder] Kansion siirtäminen
    [rename-folder] Kansion uudelleennimeäminen
    [delete-folder] Kansion poistaminen
    [add-keyword] Avainsanan lisääminen
    [create-keyword] Avainsanan luominen
    [remove-keyword] Avainsanan poistaminen valokuvista
    [rename-keyword] Avainsanan uudelleennimeäminen
    [move-keyword] Avainsanan siirtäminen
    [merge-keywords] Avainsanojen yhdistäminen
    [delete-keyword] Avainsanan poistaminen
    [custom-field] Mukautettu kenttä
    [metadata-template] Metatietopohja
    [remove-from-library] Kirjastosta poistaminen
    [resolve-similar] Samankaltaisista valokuvista päättäminen
    [rating] Arvostelu
    [label] Väritunniste
    [flag] Lippu
    [title] Otsikko
    [caption] Kuvateksti
    [creator] Tekijä
    [copyright] Tekijänoikeudet
    [location] Sijainti
    [creator-and-copyright] Tekijä ja tekijänoikeudet
    [capture-time] Kuvausaika
    [capture-time-offset] Kuvausajan siirtymä
    [import] Tuonti
   *[reset-capture-time] Kuvausajan palautus
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }ei enää muutettavaa
   *[count] { ", " }{ $count ->
        [one] { $count } valokuva
       *[other] { $count } valokuvaa
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Kumotaanko { $count ->
    [one] { $count } valokuvan tuonti
   *[other] { $count } valokuvan tuonti
}?
library-undo-import-text = Ne poistetaan kirjastosta kaikkine muutoksineen, jotka olet tehnyt tuonnin jälkeen. Niiden tiedostot jäävät levylle, ja jo aiemmin kirjastossa olleet valokuvat säilyvät ennallaan. Tee uudelleen -toiminto palauttaa kaiken, kunnes muutat kirjastossa jotakin muuta tai suljet Lumenarkin.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Muut jaetun projektin jäsenet saavat ilmoituksen, ja heidän tiedostonsa säilyvät myös.
   *[told-and-deleted] { " " }Muut jaetun projektin jäsenet saavat ilmoituksen, ja heidän saamansa tiedostot siirtyvät heidän roskakoriinsa.
}
library-undo-import-confirm = Kumoa tuonti
library-undo-import-decline = Säilytä valokuvat
library-remove-question = Poistetaanko { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} kirjastosta?
library-remove-text = Niiden muokkaukset, arvostelut ja avainsanat poistetaan. Voit kumota tämän, kunnes suljet Lumenarkin. Tiedostot jäävät levylle. Jos haluat piilottaa valokuvat vain tässä, poista ne sen sijaan kansiosta.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Muut jaetun projektin jäsenet saavat ilmoituksen, ja heidän tiedostonsa säilyvät myös.
   *[told-and-deleted] { " " }Muut jaetun projektin jäsenet saavat ilmoituksen, ja heidän saamansa tiedostot siirtyvät heidän roskakoriinsa.
}
library-remove-confirm = Poista kirjastosta
library-status-removed-from-library = Poistettu { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} kirjastosta
library-error-save-edits = Muokkausten tallentaminen epäonnistui: { $technical-details }
library-trash-question = Siirretäänkö { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} roskakoriin?
library-trash-text = Alkuperäiset valokuvat, olemassa olevat XMP-aputiedostot (molemmat nimeämiskäytännöt) ja RAW+JPEG-liitännäistiedostot aputiedostoineen siirretään käyttöjärjestelmän roskakoriin, ei poisteta pysyvästi. Kun kaikki valokuvan tiedostot on siirretty onnistuneesti, sen luettelomerkinnät, muokkaukset, arvostelut ja avainsanat poistetaan. Jaetut alkuperäiset, joihin liittyy valitsemattomia virtuaalikopioita, ohitetaan. Jos tuonnit, valvotut kansiot, viennit, aputiedostojen kirjoittaminen tai valokuvien lataaminen ovat käynnissä, Lumenark pyytää sinua odottamaan ja yrittämään uudelleen. Lumenark ei voi kumota tätä toimintoa ja tyhjentää kirjaston kumoamis- ja uudelleentekemishistorian. Jos tiedoston siirto epäonnistuu, aiemmat tiedostot voivat jo olla roskakorissa; raportti luettelee ne. Palauta ne käyttöjärjestelmän kautta ja tuo uudelleen{ $note-kind ->
    [zero] { "" }
    [told] { " " }Muut jaetun projektin jäsenet saavat ilmoituksen, ja heidän tiedostonsa säilyvät myös.
   *[told-and-deleted] { " " }Muut jaetun projektin jäsenet saavat ilmoituksen, ja heidän saamansa tiedostot siirtyvät heidän roskakoriinsa.
}
action-move-to-trash = Siirrä roskakoriin
library-trash-warning = ⚠ Tiedostot poistuvat nykyisistä kansioistaan. Tämä on eri asia kuin pelkkä poistaminen luettelosta
library-error-trash-save-edits = Tiedostoja ei siirretty, koska muokkausten tallentaminen epäonnistui: { $technical-details }
library-error-files-not-moved-busy = Tiedostoja ei siirretty: Odota, että tuonnit, valvotut kansiot, viennit, aputiedostojen kirjoittaminen ja valokuvien lataaminen valmistuvat, ja yritä sitten uudelleen
library-status-trash = { $removed-kind ->
    [zero] Yhtään valokuvaa ei poistettu kirjastosta
   *[nonzero] Siirretty { $removed ->
        [one] { $removed } valokuva
       *[other] { $removed } valokuvaa
    } roskakoriin
}{ $failed-kind ->
    [zero] { " (" }{ $files } tiedostoa{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } valokuva
       *[other] { $failed } valokuvaa
    } epäonnistui
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Tiedostot siirrettiin, mutta kirjaston päivittäminen epäonnistui: { $technical-details }
        [recheck-photo-failed] Valokuvaa ei voitu tarkistaa uudelleen ennen käsittelyä: { $technical-details }
        [changed-before-processing] Luettelo tai tiedostot muuttuivat ennen käsittelyä. Merkinnät säilytettiin; yritä roskakoriin siirtämistä uudelleen
        [catalog-changed-during-move] Luettelo muuttui tiedostojen siirron aikana. Merkinnät säilytettiin; muita tiedostoja ei siirretty
        [recheck-catalog-failed] Luetteloa ei voitu tarkistaa uudelleen tiedostojen siirron aikana: { $technical-details }. Merkinnät säilytettiin; muita tiedostoja ei siirretty
        [move-failed] Tiedostoa { $problem-path } ei voitu siirtää roskakoriin: { $technical-details }
        [catalog-changed-retry] Luettelo muuttui tiedostojen siirron aikana. Merkinnät säilytettiin; yritä roskakoriin siirtämistä uudelleen
        [catalog-remove-failed] Tiedostot siirrettiin roskakoriin, mutta luettelomerkintöjen poistaminen epäonnistui: { $technical-details }
        [same-file-as-companion] Alkuperäinen ja sen liitännäistiedosto ovat sama tiedosto
        [compare-companion-failed] Alkuperäistä ja sen liitännäistiedostoa ei voitu verrata: { $technical-details }
        [inspect-sidecars-failed] Tiedoston { $problem-path } aputiedostoja ei voitu tarkistaa: { $technical-details }
        [sidecar-cataloged-as-photo] Aputiedosto { $problem-path } on myös luetteloitu valokuvana { $problem-other }
        [check-sidecar-cataloged-failed] Ei voitu tarkistaa, onko aputiedosto { $problem-path } luetteloitu: { $technical-details }
        [check-sidecar-ownership-failed] Tiedoston { $problem-path } aputiedoston omistajuutta ei voitu tarkistaa: { $technical-details }
        [sidecar-shared] Aputiedostoa { $problem-path } käyttää myös { $problem-other }; valitse kaikki valokuvat, jotka jakavat sen
        [file-shared] { $problem-path } on myös { $problem-other } käytössä (luettelo-ID { $problem-catalog-id }). Valitse kaikki virtuaalikopiot ja viitteet ennen sen siirtämistä roskakoriin
        [not-regular-file] { $problem-path } ei ole tavallinen tiedosto
        [file-missing] { $problem-path } puuttuu
        [file-inaccessible] { $problem-path } ei ole käytettävissä: { $technical-details }
        [check-shared-failed] Ei voitu tarkistaa, onko { $problem-path } jaettu: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } on poistosuunnitelmassa useammalla kuin yhdellä polulla; kohteiden tiedostoja ei siirretty
        [same-file-check-failed] Ei voitu tarkistaa, ovatko { $problem-path } ja { $problem-other } sama tiedosto: { $technical-details }; kohteiden tiedostoja ei siirretty
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ Roskakoriin siirtäminen vaatii huomiota
library-trash-report-text = Epäonnistuneet valokuvat jäävät kirjastoon. Jo siirretyt tiedostot ovat käyttöjärjestelmän roskakorissa, eikä Lumenark voi peruuttaa siirtoa
library-trash-failure = { $path }{ "\u000A" }Tekniset tiedot: { $problem-kind ->
    [refresh-failed] Tiedostot siirrettiin, mutta kirjaston päivittäminen epäonnistui: { $technical-details }
    [recheck-photo-failed] Valokuvaa ei voitu tarkistaa uudelleen ennen käsittelyä: { $technical-details }
    [changed-before-processing] Luettelo tai tiedostot muuttuivat ennen käsittelyä. Merkinnät säilytettiin; yritä roskakoriin siirtämistä uudelleen
    [catalog-changed-during-move] Luettelo muuttui tiedostojen siirron aikana. Merkinnät säilytettiin; muita tiedostoja ei siirretty
    [recheck-catalog-failed] Luetteloa ei voitu tarkistaa uudelleen tiedostojen siirron aikana: { $technical-details }. Merkinnät säilytettiin; muita tiedostoja ei siirretty
    [move-failed] Tiedostoa { $problem-path } ei voitu siirtää roskakoriin: { $technical-details }
    [catalog-changed-retry] Luettelo muuttui tiedostojen siirron aikana. Merkinnät säilytettiin; yritä roskakoriin siirtämistä uudelleen
    [catalog-remove-failed] Tiedostot siirrettiin roskakoriin, mutta luettelomerkintöjen poistaminen epäonnistui: { $technical-details }
    [same-file-as-companion] Alkuperäinen ja sen liitännäistiedosto ovat sama tiedosto
    [compare-companion-failed] Alkuperäistä ja sen liitännäistiedostoa ei voitu verrata: { $technical-details }
    [inspect-sidecars-failed] Tiedoston { $problem-path } aputiedostoja ei voitu tarkistaa: { $technical-details }
    [sidecar-cataloged-as-photo] Aputiedosto { $problem-path } on myös luetteloitu valokuvana { $problem-other }
    [check-sidecar-cataloged-failed] Ei voitu tarkistaa, onko aputiedosto { $problem-path } luetteloitu: { $technical-details }
    [check-sidecar-ownership-failed] Tiedoston { $problem-path } aputiedoston omistajuutta ei voitu tarkistaa: { $technical-details }
    [sidecar-shared] Aputiedostoa { $problem-path } käyttää myös { $problem-other }; valitse kaikki valokuvat, jotka jakavat sen
    [file-shared] { $problem-path } on myös { $problem-other } käytössä (luettelo-ID { $problem-catalog-id }). Valitse kaikki virtuaalikopiot ja viitteet ennen sen siirtämistä roskakoriin
    [not-regular-file] { $problem-path } ei ole tavallinen tiedosto
    [file-missing] { $problem-path } puuttuu
    [file-inaccessible] { $problem-path } ei ole käytettävissä: { $technical-details }
    [check-shared-failed] Ei voitu tarkistaa, onko { $problem-path } jaettu: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } on poistosuunnitelmassa useammalla kuin yhdellä polulla; kohteiden tiedostoja ei siirretty
    [same-file-check-failed] Ei voitu tarkistaa, ovatko { $problem-path } ja { $problem-other } sama tiedosto: { $technical-details }; kohteiden tiedostoja ei siirretty
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Jo siirretty roskakoriin:{ $moved }
}
library-trash-see-report = Näytä raportti
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Tekniset tiedot: { $problem-kind ->
    [refresh-failed] Tiedostot siirrettiin, mutta kirjaston päivittäminen epäonnistui: { $technical-details }
    [recheck-photo-failed] Valokuvaa ei voitu tarkistaa uudelleen ennen käsittelyä: { $technical-details }
    [changed-before-processing] Luettelo tai tiedostot muuttuivat ennen käsittelyä. Merkinnät säilytettiin; yritä roskakoriin siirtämistä uudelleen
    [catalog-changed-during-move] Luettelo muuttui tiedostojen siirron aikana. Merkinnät säilytettiin; muita tiedostoja ei siirretty
    [recheck-catalog-failed] Luetteloa ei voitu tarkistaa uudelleen tiedostojen siirron aikana: { $technical-details }. Merkinnät säilytettiin; muita tiedostoja ei siirretty
    [move-failed] Tiedostoa { $problem-path } ei voitu siirtää roskakoriin: { $technical-details }
    [catalog-changed-retry] Luettelo muuttui tiedostojen siirron aikana. Merkinnät säilytettiin; yritä roskakoriin siirtämistä uudelleen
    [catalog-remove-failed] Tiedostot siirrettiin roskakoriin, mutta luettelomerkintöjen poistaminen epäonnistui: { $technical-details }
    [same-file-as-companion] Alkuperäinen ja sen liitännäistiedosto ovat sama tiedosto
    [compare-companion-failed] Alkuperäistä ja sen liitännäistiedostoa ei voitu verrata: { $technical-details }
    [inspect-sidecars-failed] Tiedoston { $problem-path } aputiedostoja ei voitu tarkistaa: { $technical-details }
    [sidecar-cataloged-as-photo] Aputiedosto { $problem-path } on myös luetteloitu valokuvana { $problem-other }
    [check-sidecar-cataloged-failed] Ei voitu tarkistaa, onko aputiedosto { $problem-path } luetteloitu: { $technical-details }
    [check-sidecar-ownership-failed] Tiedoston { $problem-path } aputiedoston omistajuutta ei voitu tarkistaa: { $technical-details }
    [sidecar-shared] Aputiedostoa { $problem-path } käyttää myös { $problem-other }; valitse kaikki valokuvat, jotka jakavat sen
    [file-shared] { $problem-path } on myös { $problem-other } käytössä (luettelo-ID { $problem-catalog-id }). Valitse kaikki virtuaalikopiot ja viitteet ennen sen siirtämistä roskakoriin
    [not-regular-file] { $problem-path } ei ole tavallinen tiedosto
    [file-missing] { $problem-path } puuttuu
    [file-inaccessible] { $problem-path } ei ole käytettävissä: { $technical-details }
    [check-shared-failed] Ei voitu tarkistaa, onko { $problem-path } jaettu: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } on poistosuunnitelmassa useammalla kuin yhdellä polulla; kohteiden tiedostoja ei siirretty
    [same-file-check-failed] Ei voitu tarkistaa, ovatko { $problem-path } ja { $problem-other } sama tiedosto: { $technical-details }; kohteiden tiedostoja ei siirretty
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Tallenna muokkaukset ja metatiedot aputiedostoon
library-save-sidecars-hint = Luo tai päivittää XMP-tiedoston kunkin valokuvan viereen. Muut sovellukset voivat lukea siitä arvosteluja, avainsanoja, otsikoita ja muuta. Muokkaukset sisältyvät, mutta vain Lumenark ymmärtää niitä
library-reimport-sidecars = Tuo metatiedot uudelleen aputiedostosta…
library-error-find-sidecar-changes = Aputiedostojen muutosten haku epäonnistui: { $technical-details }
library-error-write-sidecars = Aputiedostojen kirjoittaminen epäonnistui: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } aputiedosto jäi kirjoittamatta, katso asetukset
   *[other] { $count } aputiedostoa jäi kirjoittamatta, katso asetukset
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } aputiedosto muine metatietoineen jätettiin ennalleen, katso asetukset
   *[other] { $count } aputiedostoa muine metatietoineen jätettiin ennalleen, katso asetukset
}
library-error-sidecars-save-edits = Aputiedostoja ei tallennettu, koska muokkausten tallentaminen epäonnistui: { $technical-details }
library-status-saving-sidecars = Tallennetaan aputiedostoja…
library-error-save-sidecars = Aputiedostojen tallentaminen epäonnistui: { $technical-details }
library-status-sidecars-saved = Aputiedostot: { $saved } tallennettu{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } ilman tallennettavaa
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } ei tallennettu, koska virtuaalikopioilla ei ole aputiedostoa
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } muine metatietoineen jätetty ennalleen
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } epäonnistui
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = Korvataanko { $count ->
    [one] { $count } valokuvan
   *[other] { $count } valokuvan
} aputiedostot?
library-overwrite-text = Nämä tiedostot sisältävät arvosteluja, avainsanoja, otsikoita tai muokkauksia, joita ei ole kirjastossa. Nämä vakioarvot voivat kadota, jos korvaat tiedostot. Säilyttääksesi ne peruuta ja tuo metatiedot ensin uudelleen. Muiden sovellusten muokkaukset jäävät tiedostoihin. Tuntemattomat tai uudemmat kommentit estävät yhä korvaamisen; tuo ne nimenomaisesti uudelleen, jotta kommenttiketjut voidaan yhdistää.
action-overwrite = Korvaa
library-error-overwrite-sidecars = Aputiedostojen korvaaminen epäonnistui: { $technical-details }
library-overwrite-sidecars-question = Korvataanko aputiedostot?
library-overwrite-sidecars-text = Arvostelut, avainsanat, otsikot ja muut vakioarvot, joita on vain näissä tiedostoissa, voivat kadota. Muiden sovellusten muokkaukset jäävät tiedostoihin. Tuntemattomat tai uudemmat kommentit estävät yhä korvaamisen ja vaativat nimenomaisen uudelleentuonnin, jotta kommenttiketjut voidaan yhdistää.
library-reimport-question = Tuodaanko metatiedot uudelleen aputiedostoista?
library-reimport-text = Kirjaston vakiometatiedot, kuten arvostelut ja avainsanat, korvataan XMP-aputiedostoissa olevilla. Tätä ei voi kumota. Muokkaukset korvataan vain, jos Lumenark on kirjoittanut ne, ja ne jäävät historiaan. Kommentit yhdistetään pysyvän tunnisteen ja version perusteella eikä korvata; lukukelvottomista kommenttikuorista ilmoitetaan, eikä niitä tuoda osittain.
action-reimport = Tuo uudelleen
library-reimport-preview-question = Tuodaanko { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} uudelleen?
library-reimport-preview-text = Tämä uudelleentuonti korvaa vakio- ja mukautetut metatiedot. Kommentit yhdistetään pysyvän tunnisteen ja version perusteella, joten kummallekin puolelle yksilölliset merkinnät säilyvät; lukukelvoton kuori ilmoitetaan ilman merkintöjen osittaista tuontia. Tarkista vieraat kehityskartoitukset ja kaikki yhteensopivuusongelmat. Vahvistetut vieraat kartoitukset muuttavat vain vastaavia yleissäätimiä; muut kehitysmuokkaukset ja vieras XMP säilyvät.
library-error-preview-reimport = Uudelleentuonnin esikatselu epäonnistui: { $technical-details }
library-error-reimport = Metatietojen uudelleentuonti epäonnistui: { $technical-details }
library-status-reimport = Metatiedot: { $replaced } tuotu uudelleen{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } ilman aputiedostoa
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } ilman muokkauksia, jotka kuuluvat poistetulle kopiolle
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } vierasta kehityskartoitusta
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } vailla tuotuja kommentteja
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } epäonnistui
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = Lumenarkin oma graafi ohittaa muiden sovellusten asetukset.
library-sidecar-custom-metadata = Mukautetut metatiedot
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Virheellinen mukautettujen metatietojen kuori
    [unsupported-version] Mukautettujen metatietojen versio ei ole tuettu
    [invalid-definition] Virheellinen mukautetun kentän määritelmä
    [unsupported-definition] Mukautetun kentän määritelmä ei ole tuettu
    [definition-conflict] Ristiriitainen mukautetun kentän määritelmä
    [duplicate-field] Päällekkäinen mukautettu kenttä
   *[invalid-value] Virheellinen mukautetun kentän arvo
}
library-sidecar-comments-not-imported = Kommentteja ei tuotu: { $reason }
library-sidecar-assumed-process = Process 2012 (oletettu)
library-sidecar-unknown-process = tuntematon
library-sidecar-mapping-summary = { $source } — kartoitus v{ $mapping-version }, prosessi { $process }. Parametrikartoitukset eivät takaa pikselitarkkaa vastaavuutta.
library-sidecar-not-read = Aputiedostoja ei luettu
library-sidecar-settings-text = Kirjoita XMP-aputiedostot valokuvien viereen
library-sidecar-settings-hint = Muut sovellukset voivat lukea niistä arvosteluja, avainsanoja, otsikoita ja muuta. Muokkaukset sisältyvät, mutta vain Lumenark ymmärtää niitä. Tämä luo myös tiedostot valokuville, jotka ovat jo kirjastossa.
library-sidecar-naming = Uusien tiedostojen nimet
library-sidecar-naming-with-extension = valokuva.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = valokuva.xmp (Lightroom, Capture One)
library-sidecar-writing = Kirjoitetaan aputiedostoja…
library-sidecar-missing-photos = { $count ->
    [one] { $count } valokuvaa ei löytynyt. Liitä sen asema kirjoittaaksesi aputiedostot.
   *[other] { $count } valokuvaa ei löytynyt. Liitä niiden asema kirjoittaaksesi aputiedostot.
}
library-sidecar-not-written = Ei kirjoitettu
library-sidecar-unread-title = Sisältävät metadataa, jota ei ole kirjastossa
library-sidecar-unread-hint = Säilyttääksesi sen valitse kirjaston valokuvat ja tuo niiden metatiedot uudelleen.
action-try-again = Yritä uudelleen
library-sidecar-overwrite = Korvaa…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Uusi palaute gallerioista: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}
library-error-feedback-ask = Gallerioiden palautteen haku epäonnistui: { $technical-details }
library-error-feedback-store = Muutoksen tallentaminen epäonnistui: { $technical-details }
library-status-feedback-hidden = Kävijät eivät enää näe sitä
library-status-feedback-shown = Kävijät näkevät sen taas
library-error-feedback-change-visible = Kävijöiden näkemän muuttaminen epäonnistui: { $technical-details }
library-error-feedback-change-visible-not-found = Kävijöiden näkemän muuttaminen epäonnistui: Hub ei voinut tehdä tätä: Hub ei tunne sitä
library-status-feedback-one-new = Yksi uusi kommentti tai arvostelu gallerioissasi
library-status-feedback-new = { $count } uutta kommenttia tai arvostelua gallerioissasi
library-error-feedback-store-gallery = Gallerian palautteen tallentaminen epäonnistui: { $technical-details }
library-error-feedback-read = Gallerioiden palautteen lukeminen epäonnistui: { $technical-details }
library-error-feedback-store-seen = Näkemäsi tallentaminen epäonnistui: { $technical-details }
library-status-feedback-busy = Lumenark kysyy Hubilta. Yritä hetken kuluttua uudelleen
library-status-feedback-connect-hub = Yhdistä ensin Hubiin, Asetuksissa Yhteistyö-sivulla
library-feedback-from-galleries = Gallerioista
library-feedback-average = ★ { $average } ({ $count } kävijältä)
action-use = Käytä
library-feedback-use-hint = Anna valokuvalle itse sama
library-feedback-used-hint = Valokuvalla on jo sama sinulta
library-feedback-visitor = Kävijä
library-feedback-author-hint = “{ $author }”, gallerian “{ $gallery }” kävijä, { $time }
library-feedback-new-badge = Uusi
library-feedback-gallery = Galleria “{ $gallery }”
library-feedback-hidden = Piilotettu
action-show-again = Näytä taas
library-feedback-show-again-hint = Kaikki gallerian kävijät näkevät sen taas
action-hide = Piilota
library-feedback-hide-hint = Yksikään gallerian kävijä ei enää näe sitä

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Sinulla ei ole enää pääsyä kohteeseen “{ $name }”. Se jää tälle tietokoneelle, kunnes poistat sen
library-status-received-changes = Vastaanotetut muutokset: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} kohteessa “{ $name }”
library-status-removed-for-everyone = Joku poisti { $count ->
    [one] { $count } valokuvan
   *[other] { $count } valokuvaa
} kaikilta. Tiedostot ovat roskakorissa
library-error-read-shared-projects = Jaettujen projektien lukeminen epäonnistui: { $technical-details }
library-error-shared-not-synced = Jaettuja projekteja ei synkronoida: { $technical-details }
library-shared-removed-by = { $by } poisti tämän valokuvan jaetusta projektista
library-shared-removed-note = Se on yhä tällä tietokoneella. Sitä, mitä teet sille, ei lähetetä muille.
library-shared-removed-hint = Sen jaetut muokkaukset, arvostelut ja kuvaukset nollattiin
library-shared-bring-back = Palauta muokkaukset
library-shared-remove-here = Poista täältäkin…
library-shared-newer-edits = Joku muokkasi tätä valokuvaa Lumenarkin uudemmalla versiolla. Päivitä Lumenark nähdäksesi sen. Siihen asti muokkauksesi pysyvät tällä tietokoneella.
library-error-bring-edits-back = Muokkausten palauttaminen epäonnistui: { $technical-details }
library-status-edits-back = Muokkaukset on palautettu. Voit kumota ne historiassa
library-shared-limits-view = Voit vain katsella tätä jaetun projektin valokuvaa. Muokataksesi sitä luo virtuaalinen kopio, jota muut eivät näe, tai pyydä projektin omistajalta lupaa.
library-shared-limits-comment = Voit kommentoida tätä jaetun projektin valokuvaa ja arvostella sen. Muokataksesi sitä luo virtuaalinen kopio, jota muut eivät näe, tai pyydä projektin omistajalta lupaa.
library-note-for-others-delete =  Muut jaetun projektin jäsenet saavat ilmoituksen, ja heidän saamansa tiedostot siirtyvät heidän roskakoriinsa.
library-note-for-others-keep =  Muut jaetun projektin jäsenet saavat ilmoituksen, ja heidän tiedostonsa säilyvät.
library-error-retry-sync = Uudelleenyritys epäonnistui: { $technical-details }
library-sign-synced = Jaettu, synkronoitu
library-sign-busy = Jaettu, synkronoidaan
library-sign-off = Jaettu, offline
library-sign-attention = Jaettu, vaatii huomiota
library-sign-ended = Sinulla ei ole enää pääsyä tähän projektiin. Se pysyy tällä tietokoneella, kunnes poistat sen
library-sign-conflict-one = Sinä ja joku muu muutitte samaa arvoa. Napsauta päättääksesi
library-sign-conflicts = Sinä ja muut muutitte { $count } samaa arvoa. Napsauta päättääksesi
library-sign-refused = { $count ->
    [one] Hub ei hyväksynyt yhtä muutosta
   *[other] Hub ei hyväksynyt { $count } muutosta
}
library-sign-too-new = Joku muokkasi valokuvia Lumenarkin uudemmalla versiolla. Päivitä Lumenark nähdäksesi ne
library-sign-hub-off = Lumenark Hub on pois päältä, tai tämä projekti on toisessa Hubissa{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Yksi valokuva tai kansio odottaa lähettämistä" }
   *[many] { ". " }{ $waiting } valokuvaa tai kansiota odottaa lähettämistä
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Yksi valokuva tai kansio odottaa lähettämistä" }
   *[many] { ". " }{ $waiting } valokuvaa tai kansiota odottaa lähettämistä
}
library-sign-trash-problem = Joku poisti valokuvia kaikilta, mutta { $problem-kind ->
    [refresh-failed] Tiedostot siirrettiin, mutta kirjaston päivittäminen epäonnistui: { $technical-details }
    [recheck-photo-failed] Valokuvaa ei voitu tarkistaa uudelleen ennen käsittelyä: { $technical-details }
    [changed-before-processing] Luettelo tai tiedostot muuttuivat ennen käsittelyä. Merkinnät säilytettiin; yritä roskakoriin siirtämistä uudelleen
    [catalog-changed-during-move] Luettelo muuttui tiedostoja siirrettäessä. Merkinnät säilytettiin; muita tiedostoja ei siirretty
    [recheck-catalog-failed] Luetteloa ei voitu tarkistaa uudelleen tiedostoja siirrettäessä: { $technical-details }. Merkinnät säilytettiin; muita tiedostoja ei siirretty
    [move-failed] Tiedostoa { $problem-path } ei voitu siirtää roskakoriin: { $technical-details }
    [catalog-changed-retry] Luettelo muuttui tiedostoja siirrettäessä. Merkinnät säilytettiin; yritä roskakoriin siirtämistä uudelleen
    [catalog-remove-failed] Tiedostot siirrettiin roskakoriin, mutta merkintöjen poistaminen luettelosta epäonnistui: { $technical-details }
    [same-file-as-companion] Alkuperäinen ja sen liitännäistiedosto ovat sama tiedosto
    [compare-companion-failed] Alkuperäistä ja sen liitännäistiedostoa ei voitu verrata: { $technical-details }
    [inspect-sidecars-failed] Tiedoston { $problem-path } aputiedostoja ei voitu tarkistaa: { $technical-details }
    [sidecar-cataloged-as-photo] Aputiedosto { $problem-path } on luetteloitu myös valokuvana { $problem-other }
    [check-sidecar-cataloged-failed] Ei voitu tarkistaa, onko aputiedosto { $problem-path } luetteloitu: { $technical-details }
    [check-sidecar-ownership-failed] Aputiedoston { $problem-path } omistajuutta ei voitu tarkistaa: { $technical-details }
    [sidecar-shared] Aputiedostoa { $problem-path } käyttää myös { $problem-other }; valitse kaikki valokuvat, jotka käyttävät sitä
    [file-shared] Tiedostoa { $problem-path } käyttää myös { $problem-other } (luettelotunnus { $problem-catalog-id }). Valitse kaikki virtuaalikopiot ja viitteet ennen sen siirtämistä roskakoriin
    [not-regular-file] { $problem-path } ei ole tavallinen tiedosto
    [file-missing] { $problem-path } puuttuu
    [file-inaccessible] { $problem-path } ei ole käytettävissä: { $technical-details }
    [check-shared-failed] Ei voitu tarkistaa, onko { $problem-path } jaettu: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } esiintyy poistosuunnitelmassa usealla polulla; kyseisten kohteiden tiedostoja ei siirretty
    [same-file-check-failed] Ei voitu tarkistaa, ovatko { $problem-path } ja { $problem-other } sama tiedosto: { $technical-details }; kyseisten kohteiden tiedostoja ei siirretty
   *[raw] { $technical-details }
}
library-sign-waiting-files = Jaettu. Odotetaan { $count ->
    [one] { $count } valokuvan
   *[other] { $count } valokuvan
} tiedostoja toiselta tietokoneelta
library-sign-synced-time = Jaettu. Kaikki on synkronoitu{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", viimeksi " }{ $time }
}
library-sign-syncing = Jaettu. Synkronoidaan{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Yksi valokuva tai kansio odottaa lähettämistä" }
   *[many] { ". " }{ $waiting } valokuvaa tai kansiota odottaa lähettämistä
}

# Library awaited-photo previews.
library-awaited-video-short = Ei tällä tietokoneella
library-awaited-video-long = Tämä video on toisella tietokoneella. Tässä projektissa jaetaan vain valokuvien esikatselukuvia
library-awaited-no-file-short = Tiedosto ei ole vielä täällä
library-awaited-no-file-long = Tiedosto on toisella tietokoneella. Se saapuu, kun Lumenark on siellä avoinna
library-awaited-outdated-short = Odottaa uutta esikatselukuvaa
library-awaited-outdated-long = Joku muokkasi tätä valokuvaa esikatselukuvan luomisen jälkeen. Uusi saapuu, kun Lumenark on avoinna tietokoneella, jolla alkuperäinen on
library-awaited-preview-short = Esikatselu
library-awaited-preview-original-long = Alkuperäinen on matkalla. Voit muokata valokuvaa, kun se on täällä
library-awaited-preview-only-long = Tässä projektissa jaetaan vain esikatselukuvia. Voit arvostella ja kuvailla valokuvaa, mutta et muokata sitä

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Sinun
    [edit] Voit muokata
    [comment-and-rate] Voit kommentoida ja arvostella
   *[view] Voit katsella
}
library-connect-hub = Yhdistä ensin Hubiin Asetusten Yhteistyö-sivulla
library-connect-hub-page = Yhdistä ensin Hubiin Asetusten Yhteistyö-sivulla.
library-shared-projects-title = Jaetut projektit
library-shared-on-this-computer = Tällä tietokoneella
library-shared-none-can-share = Ei mitään. Voit jakaa projektin valitsemalla sen valikosta “Jaa…”.
library-shared-none-cannot-share = Ei mitään. Osallistu projektiin syöttämällä kutsun koodi.
library-waiting-for-hub = Odotetaan Hubia…
library-shared-too-large = { $count ->
    [one] { $count } valokuvaa
   *[other] { $count } valokuvaa
} ei voida lähettää, koska Hub ei hyväksy tämän kokoisia tiedostoja
library-shared-show-photos = Näytä valokuvat
library-shared-decide = Päätä…
library-shared-delete-received = Poista saadut tiedostot…
library-shared-keep-normal = Säilytä normaalina projektina…
library-shared-keep-only-here = Säilytä vain täällä
library-shared-keep-only-here-hint = Älä lähetä muutoksia, joita Hub ei hyväksynyt. Muut eivät näe niitä
library-shared-only-in-hub = Vain Hubissa
library-shared-none-other = Ei mitään. Projektit, jotka jaat tai joihin liityt toisella tietokoneella, näkyvät tässä.
library-shared-add-to-computer = Lisää tälle tietokoneelle
library-shared-join-with-code = Liity koodilla
library-shared-code-hint = Kutsun koodi
library-shared-join = Liity
library-share-question = Jaetaanko “{ $name }”?
library-share-question-text = { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} muokkauksineen, arvosteluineen, avainsanoineen, kuvauksineen, sijaintitietoineen ja kommentteineen lähetetään palvelimelle { $server }, ja myöhemmin myös muutokset. Hubin ylläpitäjä näkee ne.
library-share-send-originals = Lähetä alkuperäiset tiedostot
library-share-originals-hint = Muut voivat muokata valokuvia ja nähdä kaikki muokkaukset heti.
library-share-previews-hint = Muut saavat vain pienempiä kuvia, joita he voivat arvostella ja kuvailla.
library-share-files-hint = Tiedostot lähetetään, kun Lumenark on avoinna tällä tietokoneella.
action-share = Jaa
library-stop-sharing-question = Lopetetaanko jakaminen?
library-stop-sharing-text = Siitä tulee tällä tietokoneella normaali projekti kaikkine valokuvineen ja muokkauksineen. Vielä lähettämättömät muutokset jäävät vain tänne.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }{ $without ->
        [one] { $without } valokuvan alkuperäistä ei ole
       *[other] { $without } valokuvan alkuperäisiä ei ole
    } tällä tietokoneella. Niitä ei enää saavu, eikä niistä ole tämän jälkeen esikatselukuvaa.
}
library-stop-sharing-accept = Lopeta jakaminen
library-stop-for-everybody = Kaikilta
library-stop-for-everybody-hint = Muut säilyttävät mitä heillä on, mutta eivät saa enää muutoksia.
library-leave-question = Poistutaanko projektista?
library-leave-text = Et saa enää muutoksia millään tietokoneellasi. Omistaja voi kutsua sinut uudelleen. Vielä lähettämättömät muutoksesi jäävät vain tänne.
action-leave = Poistu
library-leave-delete-received = Poista saamani
library-leave-delete-hint = Muiden tiedostot siirtyvät roskakoriin, ja heidän valokuvansa sekä niihin tekemäsi muokkaukset poistetaan kirjastosta. Sitä ei voi kumota Lumenarkissa. Lisäämäsi valokuvat säilyvät.
library-leave-keep-hint = Siitä tulee tällä tietokoneella normaali projekti kaikkine valokuvineen ja muokkauksineen.
library-delete-received-question = Poistetaanko saadut tiedostot?
library-delete-received-text = Muiden { $count ->
    [one] { $count } valokuvan
   *[other] { $count } valokuvan
} tiedostot siirtyvät roskakoriin. Valokuvat ja niihin tekemäsi muokkaukset poistetaan kirjastosta. Sitä ei voi kumota Lumenarkissa. Lisäämäsi valokuvat säilyvät.
library-keep-normal-question = Säilytetäänkö se normaalina projektina?
library-keep-normal-text = Kaikki valokuvat ja muokkaukset säilyvät. Yhteys jaettuun projektiin on katkaistu.
action-keep = Säilytä
library-status-project-shared = “{ $name }” on jaettu
library-error-share-project = Projektin jakaminen epäonnistui: { $technical-details }
library-status-project-not-shared = Projektia ei enää jaeta tällä tietokoneella
library-error-stop-sharing = Jakamisen lopettaminen epäonnistui: { $technical-details }
library-status-project-already-here = Tämä projekti on jo tällä tietokoneella
library-status-receiving-project = Vastaanotetaan “{ $name }”
library-error-add-project = Projektin lisääminen epäonnistui: { $technical-details }
library-error-leave-project = Projektista poistuminen epäonnistui: { $technical-details }
library-status-moving-received-files = Siirretään saatuja tiedostoja roskakoriin…
library-error-delete-received-files = Saatujen tiedostojen poistaminen epäonnistui: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } valokuvaa ei voitu poistaa, ja se jää
   *[other] { $count } valokuvaa ei voitu poistaa, ja ne jäävät
} kirjastoon: { $problem-kind ->
    [refresh-failed] Tiedostot siirrettiin, mutta kirjaston päivittäminen epäonnistui: { $technical-details }
    [recheck-photo-failed] Valokuvaa ei voitu tarkistaa uudelleen ennen käsittelyä: { $technical-details }
    [changed-before-processing] Luettelo tai tiedostot muuttuivat ennen käsittelyä. Merkinnät säilytettiin; yritä roskakoriin siirtämistä uudelleen
    [catalog-changed-during-move] Luettelo muuttui tiedostoja siirrettäessä. Merkinnät säilytettiin; muita tiedostoja ei siirretty
    [recheck-catalog-failed] Luetteloa ei voitu tarkistaa uudelleen tiedostoja siirrettäessä: { $technical-details }. Merkinnät säilytettiin; muita tiedostoja ei siirretty
    [move-failed] Tiedostoa { $problem-path } ei voitu siirtää roskakoriin: { $technical-details }
    [catalog-changed-retry] Luettelo muuttui tiedostoja siirrettäessä. Merkinnät säilytettiin; yritä roskakoriin siirtämistä uudelleen
    [catalog-remove-failed] Tiedostot siirrettiin roskakoriin, mutta merkintöjen poistaminen luettelosta epäonnistui: { $technical-details }
    [same-file-as-companion] Alkuperäinen ja sen liitännäistiedosto ovat sama tiedosto
    [compare-companion-failed] Alkuperäistä ja sen liitännäistiedostoa ei voitu verrata: { $technical-details }
    [inspect-sidecars-failed] Tiedoston { $problem-path } aputiedostoja ei voitu tarkistaa: { $technical-details }
    [sidecar-cataloged-as-photo] Aputiedosto { $problem-path } on luetteloitu myös valokuvana { $problem-other }
    [check-sidecar-cataloged-failed] Ei voitu tarkistaa, onko aputiedosto { $problem-path } luetteloitu: { $technical-details }
    [check-sidecar-ownership-failed] Aputiedoston { $problem-path } omistajuutta ei voitu tarkistaa: { $technical-details }
    [sidecar-shared] Aputiedostoa { $problem-path } käyttää myös { $problem-other }; valitse kaikki valokuvat, jotka käyttävät sitä
    [file-shared] Tiedostoa { $problem-path } käyttää myös { $problem-other } (luettelotunnus { $problem-catalog-id }). Valitse kaikki virtuaalikopiot ja viitteet ennen sen siirtämistä roskakoriin
    [not-regular-file] { $problem-path } ei ole tavallinen tiedosto
    [file-missing] { $problem-path } puuttuu
    [file-inaccessible] { $problem-path } ei ole käytettävissä: { $technical-details }
    [check-shared-failed] Ei voitu tarkistaa, onko { $problem-path } jaettu: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } esiintyy poistosuunnitelmassa usealla polulla; kyseisten kohteiden tiedostoja ei siirretty
    [same-file-check-failed] Ei voitu tarkistaa, ovatko { $problem-path } ja { $problem-other } sama tiedosto: { $technical-details }; kyseisten kohteiden tiedostoja ei siirretty
   *[raw] { $technical-details }
}
library-status-removed-others = Poistettiin { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} muilta tältä tietokoneelta
library-status-changes-stay-here = Nämä muutokset jäävät vain tälle tietokoneelle
library-error-keep-changes = Muutosten säilyttäminen epäonnistui: { $technical-details }
library-error-store-project-settings = Projektin asetusten tallentaminen epäonnistui: { $technical-details }
library-member-rights = { $rights ->
    [view] Katselu
    [comment-and-rate] Kommentointi ja arvostelu
    [edit] Muokkaus
   *[owner] Omistaja
}
library-member-rights-hint = { $rights ->
    [view] He näkevät valokuvat kaikkine muokkauksineen ja saavat tiedostot.
    [comment-and-rate] He voivat myös kirjoittaa kommentteja, antaa tähtiä ja asettaa väritunnisteita.
   *[edit] He voivat muuttaa kaikkea sekä lisätä ja poistaa valokuvia.
}
library-members-owner-only = Vain projektin omistaja voi kutsua ja poistaa henkilöitä.
library-members-delete-files = Poista tiedostot kaikilta
library-members-delete-files-hint = Jos joku poistaa valokuvan projektista, muiden saama tiedosto siirtyy heidän roskakoriinsa. Itse lisätyt tiedostot säilyvät aina, samoin valokuvat, joissa on lähettämättömiä muutoksia. Ilman tätä saatuja tiedostoja ei koskaan poisteta.
library-members-header = Jäsenet
action-refresh = Päivitä
library-members-nobody = Kellään muulla ei ole pääsyä.
library-members-since = alkaen { $date }
library-members-remove = Poista…
library-members-invite = Kutsu joku
library-members-no-permissions = Tässä Hub-versiossa ei ole käyttöoikeuksia, joten kaikki kutsumasi voivat muuttaa kaikkea. Päivitä Hub valitaksesi, mitä he saavat tehdä.
library-members-they-can = He voivat
library-members-create-code = Luo koodi
library-members-invitation-text = Yhdelle henkilölle käyttöoikeudella “{ $rights }”. Se on voimassa vielä { $minutes } minuuttia.
library-members-invitation-hint = He tarvitsevat myös Hubin osoitteen. He syöttävät molemmat Asetusten Yhteistyö-sivulla tai vain koodin kohdassa “Jaetut projektit”, jos he jo käyttävät tätä Hubia.
library-members-title = Henkilöt projektissa “{ $name }”
library-members-remove-question = Poistetaanko { $name } projektista?
library-members-remove-text = Hän ei saa enää muutoksia millään tietokoneellaan. Jo saadut tiedostot ja muokkaukset jäävät hänelle, eikä kukaan voi ottaa niitä takaisin.
library-conflict-field = { $field ->
    [edits] Muokkaukset
    [rating] Arvostelu
    [color] Väritunniste
    [flag] Lippu
    [title] Otsikko
    [caption] Kuvaus
    [creator] Tekijä
    [copyright] Tekijänoikeudet
    [location] Sijainti
    [capture-time] Kuvausaika
    [custom] Mukautettu kenttä
    [name] Nimi
   *[value] Arvo
}
library-conflict-value-none = Ei mitään
library-conflict-value-rating = { $value } / 5 tähteä
library-conflict-value-rejected = Hylätty
library-conflict-value-picked = Valittu
library-conflict-value-removed = Poistettu
library-conflicts-title = Sinun ja muiden muuttamat
library-conflicts-text = Sinä ja joku muu muutitte näitä arvoja samaan aikaan. Valokuvasi säilyttävät arvosi, kunnes päätät, ja muut säilyttävät omansa.
library-conflicts-keep-mine = Säilytä kaikki omani…
library-conflicts-use-theirs = Käytä kaikkia muiden…
library-conflicts-field-of = { $field } / { $name }
library-conflicts-you = Sinä
library-conflicts-keep-mine-button = Säilytä omat
library-conflicts-use-theirs-button = Käytä muiden
library-conflicts-use-all-question = Otetaanko muilta { $count } arvoa käyttöön?
library-conflicts-keep-all-question = Säilytetäänkö { $count } arvoasi?
library-conflicts-use-all-text = Omat arvosi korvataan. Muokkauksesi jäävät valokuvien historiaan, mutta arvostelujasi, tunnisteitasi ja kuvauksiasi ei voida palauttaa.
library-conflicts-keep-all-text = Ne korvaavat muiden arvot kaikilla tietokoneilla. Muokkaukset jäävät valokuvien historiaan.
library-conflicts-use-for-all = Käytä kaikille
library-error-read-conflicts = Päätettävien asioiden lukeminen epäonnistui: { $technical-details }
library-error-store-decision = Päätöksesi tallentaminen epäonnistui: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Tuontia ei aloitettu
    [running] Tuonti käynnissä
    [interrupted] Tuonti keskeytyi
    [failed] Tuonti epäonnistui
    [cancelled] Tuonti pysäytetty
   *[completed] Tuonti valmis
}: { $added } lisätty{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG:tä yhdistetty RAW-tiedostoon
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } jo kirjastossa
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } löydetty uudelleen
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } korvattu
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } XMP-aputiedoston kanssa
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } muissa muodoissa ohitettu
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } epäonnistui
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } ei poistettu lähteestä
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } muiden ohjelmien kehitysasetuksilla
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } jäljellä
}

import-report-title = Tuontiraportti

import-report-not-imported = Ei tuotu

import-report-not-removed = Tuotu, mutta yhä kamerassa tai kortilla

import-report-failed-sidecars = Tuotu ilman XMP-aputiedostoa

import-report-comment-issues = Tuotu ilman kommentteja (vakiometatiedot säilytettiin)

import-report-foreign-edits-title = Muiden ohjelmien muokkauksia löydettiin

import-report-foreign-edits-description = Tuetut yleiset kentät tuodaan mahdollisuuksien mukaan. Vieras XMP jää tiedostoihin.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}

import-report-develop-title = Vieraiden kehitysasetusten yhteensopivuus

import-report-develop-summary = { $image } — { $source } (kartoitus v{ $mapping-version }, prosessi { $process-kind ->
    [version] { $process }
    [assumed-2012] oletettu Process 2012
   *[unknown] tuntematon
})

import-report-develop-counts = { $mapped } kartoitettu, { $changed } muutettu; { $applied ->
    [applied] käytetty
   *[not-applied] ei käytetty
}

status-importing-photos = Tuodaan valokuvia…

status-import-stopping = Pysäytetään…

import-action-stop = Pysäytä tuonti
import-stop-question = Pysäytetäänkö tämä tuonti?
import-stop-text = { $done } / { $total } tiedostoa valmiina. Jo tuodut valokuvat jäävät kirjastoon, ja voit jatkaa lopuilla myöhemmin. Tuonti jatkuu, kunnes päätät.
import-stop-decline = Jatka tuontia

import-progress = { $done } / { $total }

import-job-problem = { $state ->
    [pending] Tuontia ei aloitettu
    [running] Tuonti käynnissä
    [interrupted] Tuonti keskeytyi
    [failed] Tuonti epäonnistui
    [cancelled] Tuonti pysäytetty
   *[completed] Tuonti valmis
}: { $technical-details }

error-import-not-finished = Tuonti ei ole valmis: { $technical-details }

error-import-history-read = Viimeisimpien tuontien lukeminen epäonnistui: { $technical-details }

error-import-history = Tuontihistorian päivittäminen epäonnistui: { $technical-details }

import-interrupted = Tuonti keskeytyi

import-left-to-import = { $count ->
    [one] { $count } valokuva odottaa tuontia
   *[other] { $count } valokuvaa odottaa tuontia
}

import-action-show = Näytä

import-action-continue = Jatka

import-action-continue-import = Jatka tuontia

import-continue-hint = Tuo loput samoilla valinnoilla

import-interrupted-count = { $count ->
    [one] { $count } tuonti keskeytyi
   *[other] { $count } tuontia keskeytyi
}

import-history-title = Tuontihistoria

import-history-preserved = Valokuvat jäävät kirjastoon, vaikka poistat tuonnin tästä luettelosta.

import-history-empty = Ei vielä tuonteja

import-history-running = Tuonti käynnissä. Tilapalkki näyttää edistymisen

import-history-unreadable = Näitä ei voida lukea

import-action-retry-failed = Yritä epäonnistuneita uudelleen

import-retry-hint = Tuo epäonnistuneet tiedostot uudelleen, esimerkiksi kun olet vapauttanut levytilaa

import-action-show-report = Näytä raportti

import-report-hint = Listaa ongelmalliset tiedostot

import-action-remove = Poista

import-remove-hint = Unohda tämä tuonti. Valokuvat jäävät kirjastoon

import-wait-finished = Odota, kunnes nykyinen tuonti on valmis

import-none = Ei mitään

import-button = Tuo { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } valokuva
   *[other] { $photos } valokuvaa
}
    [videos] { $videos ->
    [one] { $videos } video
   *[other] { $videos } videota
}
   *[both] { $photos ->
    [one] { $photos } valokuva
   *[other] { $photos } valokuvaa
} ja { $videos ->
    [one] { $videos } video
   *[other] { $videos } videota
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }ohita { $skipped }
}

import-folder-in-library = Kansio kirjastossa

import-create-folder-inside = Luo sen sisään uusi kansio

import-create-folder = Luo uusi kansio

import-folder-name-hint = Kansion nimi

import-missing-select-photos = Valitse ensin tuotavat valokuvat

import-missing-destination = Valitse ensin valokuvien kansio

import-missing-folder-name = Anna ensin nimi uudelle kansiolle

import-from = Lähde

import-folder-with-photos = Kansio, jossa on valokuvia

import-memory-card = Muistikortti: { $name }

import-camera = Kamera: { $name }

import-looking-for-devices = Etsitään kameroita ja muistikortteja…

import-no-devices = Kameraa tai muistikorttia ei ole kytketty.

import-search-again = Hae uudelleen

import-include-subfolders = Ota alikansiot mukaan

import-create-source-folders = Luo lähteen kansiot

import-only-new-photos = Vain uudet valokuvat

import-only-show-new-photos = Näytä vain uudet valokuvat

import-all-formats = Kaikki muodot

import-select-all = Valitse kaikki

import-select-none = Poista valinta

import-photo-size-hint = Valokuvien koko

import-compare-library = Vertaa { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} kirjastoon…

import-compare-library-hint = Kirjastossa voi jo olla nämä valokuvat. Valitse, ohitetaanko ne, korvataanko kirjaston valokuva vai säilytetäänkö molemmat

import-filter-shown = Näytetään { $shown } / { $all }, valittuna { $selected }

import-comparing-library = Verrataan kirjastoon: { $checked } / { $all }

import-looking-similar = Etsitään samankaltaisia valokuvia: jäljellä { $count }

import-library-not-compared = { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} kirjastosta vielä vertaamatta

import-unsupported-count = Muissa tiedostomuodoissa: { $count }

import-exports-left-out = Vientejä sisältävät kansiot, ei näytetä: { $count }

import-exports-left-out-hint = Projektien viennit eivät ole tuotavia valokuvia. Valitse tällainen kansio itse tuodaksesi ne.

import-unreadable-folders = Kansiot, joita ei voitu lukea: { $count }

import-not-read = Ei luettu

import-looking-for-photos = Etsitään valokuvia…

import-choose-source = Valitse kamera tai kansio, jossa on valokuvia.

import-no-photos = Täällä ei ole valokuvia.

import-no-filter-match = Yksikään valokuva ei täsmää suodattimeen.

import-compare-with-library = Vertaa kirjastoon

import-compare-with-similar-new = Vertaa samankaltaisiin uusiin valokuviin

import-compare-with-similar-new-ellipsis = Vertaa samankaltaisiin uusiin valokuviin…

import-compare-with-library-ellipsis = Vertaa kirjastoon…

import-choose = Valitse…

import-combine-raw-jpeg = Yhdistä RAW ja JPEG

import-combine-raw-jpeg-hint = Saman nimiset RAW- ja JPEG- tai HEIC-tiedostot samassa kansiossa muodostavat yhden valokuvan. Lumenark muokkaa RAW-tiedostoa ja säilyttää toisen sen kanssa

import-include-videos = Ota videot mukaan

import-include-videos-hint = Videot saavat arvostelut, avainsanat ja kansiot kuten valokuvat. Ne avautuvat järjestelmän oletussoittimessa

import-look-for-similar = Etsi samankaltaisia valokuvia

import-look-for-similar-hint = Vertaa uusien valokuvien ulkonäköä kirjaston valokuviin, esimerkiksi pienempien kopioiden löytämiseksi. Jokainen valokuva luetaan kokonaan, joten se kestää kauemmin. Samankaltaiset valokuvat tuodaan, ellet toisin päätä

import-similar-library-hint = Samankaltaisia valokuvia löydetään vain, jos kirjasto on verrattu aiemmin. Käytä siihen Kirjaston toimintoa “Etsi samankaltaisia valokuvia…”

import-similar-disabled-camera = Ei kameroille, koska niiden esikatselukuvat ovat liian pieniä

import-leave-files = Jätä ne paikoilleen

import-camera-copy-disabled-hint = Kamerassa tai muistikortilla olevat valokuvat on kopioitava, koska se ei ole aina yhdistettynä

import-copy-to-folder = Kopioi ne kansioon

import-source-stays = Lähde säilyy ennallaan

import-move-to-folder = Siirrä ne kansioon

import-move-hint = Jokainen valokuva poistetaan lähteestä, kun sen kopio on tarkistettu

import-destination-folder = Valokuvien kansio

import-by-date = Käytä alikansioita vuodelle, kuukaudelle ja päivälle

import-back-to-library-hint = Takaisin kirjastoon (Esc)

import-folder-missing = Kansiota ei ole olemassa: { $path }

import-project-folder = Projektin kansiossa levyllä

import-project-folder-hint = Ehdotettu, koska valokuvat ovat tätä projektia varten. Tiedostot, jotka jo ovat sen kansiossa, jäävät paikoilleen. Toinen valinta koskee vain tätä kertaa.

import-new-photos = Uudet valokuvat

import-preset = Esiasetus

import-edits = Muokkaukset

import-keywords = Avainsanat

import-keywords-example-hint = Asiakas X, Paikat/Italia

import-keywords-separator-hint = Erotettu pilkuilla. /-merkki sijoittaa avainsanan toisen alle

import-metadata = Metatiedot

import-template-deleted = Poistettu mallipohja

import-custom-template-hint = Täyttää mukautetut kentät, joille valokuvilla ei ole arvoa

import-same-as-previous = Sama kuin edellisessä valokuvassa

import-previous-edits-hint = Sen säädöt ilman tasoja, korjauksia ja rajausta

import-no-develop-presets = Tallenna esiasetukset Kehitykseen valitaksesi ne tässä

import-only-watched-folder = Vain valvotulle kansiolle

import-delete = Poista

import-delete-preset-hint = Kirjasto ei muutu

import-save-ellipsis = Tallenna…

import-save-preset-hint = Tallenna alla olevat valinnat käyttääksesi niitä uudelleen

import-preset-name-hint = Esiasetuksen nimi

import-action-save = Tallenna

import-action-replace = Korvaa

import-save-presets-error = Esiasetusten tallentaminen epäonnistui: { $technical-details }

import-edits-as-imported = Kuten tuotaessa

import-edits-from-library = Kirjastossa olevan valokuvan

import-choice-name = { $choice ->
    [skip] Ohita
    [replace] Korvaa
    [keep-both] Säilytä molemmat
   *[undecided] Päättämätön
}

import-choice-description = { $choice ->
    [skip] Säilytä vain kirjaston valokuva
    [replace] Käytä uutta tiedostoa kirjaston muokkauksin ja arvosteluin
   *[keep-both] Tuo uusi tiedosto toisena valokuvana
}

import-badge = { $kind ->
    [replaces] Korvaa
    [keep-both] Säilytä molemmat
    [keep] Säilytä
    [in-library] Kirjastossa
    [same-shot] Sama otos kirjastossa
    [similar-in-library] Samankaltainen kirjastossa
    [similar-new] Samankaltainen uusi valokuva
    [sharpest] Terävämpi
    [stays] Pysyy
   *[similar] Samankaltainen
}

import-review-title = { $side ->
    [new-file] Uusi tiedosto
    [in-library] Kirjastossa
    [stays] Pysyy
   *[similar] Samankaltainen
}

import-facts-label = { $field ->
    [name] Nimi
    [pixels] Pikselit
    [file-size] Tiedostokoko
    [taken] Otettu
    [folder] Kansio
   *[edits] Muokkaukset
}

import-edits-text = { $state ->
    [edited] Muokattu
   *[not-edited] Ei muokattu
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }virtuaalikopio { $variant }
}

import-loading = Ladataan…

import-only-small-preview = Vain pieni esikatselu, kunnes se on tuotu

import-all-photos = Kaikki valokuvat

import-back-to-all-photos-hint = Takaisin kaikkiin valokuviin (Esc)

import-previous-photo-hint = Edellinen valokuva (vasen nuolinäppäin)

import-next-photo-hint = Seuraava valokuva (oikea nuolinäppäin)

import-review-similar-look = Näyttää samankaltaiselta. Se voi olla kopio tai toinen valokuva samasta kohteesta

import-review-same-shot = Sama nimi ja aika, mutta eri tiedosto

import-review-camera-same = Sama nimi, koko ja aika

import-review-identical = Tiedostot ovat identtisiä

import-copy-number = Kopio { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Näppäin { $number }
    [replace] Aiempaa tiedostoa ei poisteta. Virtuaalikopiot käyttävät myös uutta tiedostoa. Näppäin { $number }
   *[keep-both] Kirjaston valokuva ei muutu. Näppäin { $number }
}

import-choice-disabled-hint = Kirjastossa on tämä tiedosto RAW-valokuvan JPEG-tiedostona, tai vain toinen niistä on RAW-tiedosto. Samat muokkaukset eivät sopisi

import-use-choice-for-all = Käytä “{ $choice ->
    [skip] Ohita
    [replace] Korvaa
   *[keep-both] Säilytä molemmat
}” kaikille { $count } { $kind ->
    [identical] identtiselle
   *[matching] täsmäävälle
} valokuville

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Ohita: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Korvaa: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Säilytä molemmat: { $keep-both }
}

import-watch-folder-with-new-photos = Kansio, jossa on uusia valokuvia

import-watch-combine-hint = Otoksen RAW- ja JPEG-tiedosto muodostavat yhden valokuvan

import-watch-show-each-large = Näytä jokainen uusi valokuva suurena

import-watch-description = Tämän kansion uudet valokuvat tuodaan heti. Valitse kansio, johon kamerasi ohjelmisto tallentaa valokuvat.

import-watch-folder-to-watch = Valvottava kansio

import-watch-import-existing = Tuo jo olemassa olevat valokuvat

import-watch-missing-folder = Valitse ensin valvottava kansio

import-watch-title = Valvo kansiota

import-watch-start = Aloita valvonta

import-watching = Valvotaan { $folder }

import-watching-without-exports = Valvotaan { $folder }, ilman projektien vientejä

import-watch-session-ended = Istunto on päättynyt: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} lisätty

import-watch-stopped = Kansion valvonta lopetettu: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} lisätty

import-watch-internal-error = Kansion valvonta lopetettu: tapahtui sisäinen virhe

import-watch-new-photos = Uudet valokuvat: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}

import-watch-stop = Lopeta valvonta

import-watch-show-new-photos = Näytä uudet valokuvat

import-watch-show-new-photos-hint = Näytä jokainen uusi valokuva suurena, kun Kirjasto on auki

import-watch-not-imported = { $count } ei tuotu

import-watch-retry-hint = Yritetty uudelleen automaattisesti

import-watch-unavailable = Valvottu kansio ei ole käytettävissä

import-watch-session-count = { $name }: { $count } uutta

import-watch-folder-count = Valvotaan { $name }: { $count } uutta

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Kansio kaikille istunnoille
import-tether-subfolders = { $subfolders ->
    [none] Ei alikansioita
    [by-hour] Alikansio jokaiselle tunnille
   *[by-shot-number] Alikansio jokaista 100 otosta kohden
}
import-tether-missing-library = Asenna libgphoto2 ensin
import-tether-missing-session-name = Anna istunnolle nimi ensin
import-tether-missing-folder = Valitse ensin, minne valokuvat tallennetaan
import-tether-install-macos = Asenna se Homebrewillä: brew install libgphoto2
import-tether-install-linux = Asenna paketti libgphoto2 (Fedora) tai libgphoto2-6 (Debian ja Ubuntu)
import-tether-library-missing = Kameroiden ohjaus tarvitsee vapaan kirjaston libgphoto2, jota ei löytynyt.
import-tether-error-library-missing = libgphoto2:ta ei ole asennettu: { $technical-details }
import-tether-error-in-use = Toinen ohjelma käyttää kameraa. Sulje ohjelmat, jotka näyttävät sen valokuvia
import-tether-error-disconnected = Yhteys kameraan katkesi
import-tether-error-busy = Kamera on varattu
import-tether-error-not-supported = Kamera ei tue tätä
import-tether-check-again = Tarkista uudelleen
import-tether-watch-works = “Valvo kansiota…” toimii ilman sitä.
import-tether-description = Istunnon valokuvat tallennetaan omaan kansioonsa ja tuodaan.
import-tether-session-label = Istunto
import-tether-session-name-hint = Istunnon nimi
import-tether-save-folder-in = Tallenna sen kansio kohteeseen
import-tether-session-exists = Tämä istunto on jo olemassa, ja sitä jatketaan.
import-tether-session-title = Tether-istunto
import-tether-start-session = Aloita istunto
import-tether-next-photos-title = Seuraavat valokuvat
import-tether-next-photos-description = Mitä tämän istunnon seuraavat valokuvat saavat tuotaessa.
import-tether-use-for-next = Käytä seuraaville valokuville
import-tether-setting-name = { $kind ->
    [shutter-speed] Suljinaika
    [aperture] Aukko
    [iso] ISO
    [exposure-compensation] Valotuskorjaus
    [white-balance] Valkotasapaino
    [focus-mode] Tarkennustila
   *[storage] Tallenna valokuvat kohteeseen
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] Tarkennus
   *[storage] Tallenna
}
import-tether-setting-fixed-hint = { $name }, kameran valitsema
import-tether-storage-choice = { $storage ->
    [internal-ram] Vain tämä tietokone
   *[memory-card] Myös muistikortti
}
import-tether-capturing = Kuvataan…
import-tether-capture = Kuvaa
import-tether-take-photo = Ota valokuva
import-tether-firmware = Firmware { $version }
import-tether-firmware-unknown = Firmware ei tiedossa
import-tether-live-view = Reaaliaikakuva
import-tether-connecting = Yhdistetään…
import-tether-disconnect = Katkaise yhteys
import-tether-session-ellipsis = Tether-istunto…
import-tether-button-hint = Ohjaa USB:llä yhdistettyä kameraa ja tuo sen valokuvat heti
import-tether-session-started = Käynnistetty “{ $name }”
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Tallennetaan viimeisiä valokuvia…
import-tether-connect-hint = Yhdistä kamera USB-kaapelilla ja kytke se päälle.
import-tether-connect-camera = Yhdistä { $model }
import-tether-next-photos-hint = Valitse muokkaukset ja avainsanat, jotka seuraavat valokuvat saavat
import-tether-next-photos-ellipsis = Seuraavat valokuvat…
import-tether-end-session = Lopeta istunto
import-tether-live-view-of = Reaaliaikakuva kamerasta { $model }
import-tether-close-live-view = Sulje reaaliaikakuva

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Pinoa samankaltaiset valokuvat
import-stacks-toggle-hint = Näytä samankaltaisilta näyttävät uudet valokuvat yhtenä. Kaikki tuodaan, ellet toisin päätä
import-groups-decided = { $groups ->
    [one] { $groups } ryhmä, { $decided } päätetty
   *[other] { $groups } ryhmää, { $decided } päätetty
}
import-groups-review = Tarkista ryhmät…
import-groups-review-hint = Vertaa samankaltaisia uusia valokuvia rinnakkain ja valitse, mitkä tuodaan
# Short labels on a small photo.
import-stack-identical = Identtiset tiedostot
import-stack-burst = Sarja · { $seconds } s
import-stack-same-time = Sama aika
import-stack-similar = Samankaltainen
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } identtinen tiedosto
   *[other] { $count } identtistä tiedostoa
}
import-stack-title-burst = { $count ->
    [one] Sarja · { $count } valokuva { $seconds } s:ssa
   *[other] Sarja · { $count } valokuvaa { $seconds } s:ssa
}
import-stack-title-same-time = { $count ->
    [one] { $count } samankaltainen valokuva samalla ajanhetkellä
   *[other] { $count } samankaltaista valokuvaa samalla ajanhetkellä
}
import-stack-title-similar = { $count ->
    [one] { $count } samankaltainen valokuva
   *[other] { $count } samankaltaista valokuvaa
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } / { $count }
import-stack-library = { $count } samankaltaista kirjastossa
import-stack-open-hint = Näytä kaikki napsauttamalla
import-stack-close-hint = Piilota ne napsauttamalla uudelleen
import-stack-compare = Vertaa…
import-stack-compare-hint = Vertaa näitä valokuvia rinnakkain (välilyöntinäppäin)
import-stack-keep-all = Säilytä kaikki
import-stack-keep-all-hint = Tuo kaikki, myös identtiset tiedostot, äläkä ryhmittele niitä enää yhdessä
import-stack-collapse = Tiivistä
import-stack-collapse-hint = Näytä ne taas yhtenä pinona (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Paras tähän asti
import-group-number = Ryhmä { $number } / { $total }
import-group-counts = { $kept } säilytetty · { $skipped } ohitettu · { $undecided } päättämätön
import-group-previous-hint = Edellinen ryhmä (ylänuolinäppäin)
import-group-next-hint = Seuraava ryhmä (alanuolinäppäin)
import-group-skip = Ohita
import-group-skip-text = Älä tuo oikeanpuoleista valokuvaa
import-group-skip-hint = Tiedosto jää paikoilleen
import-group-keep = Säilytä
import-group-keep-text = Tuo molemmat, äläkä ryhmittele niitä enää yhdessä
import-group-keep-hint = Myös valokuvat, joista ei ole päätöstä, tuodaan, mutta Kirjasto löytää ne uudelleen
import-group-better = Parempi
import-group-better-text = Vertaa muita oikeanpuoleiseen valokuvaan
import-group-better-hint = Siitä tulee paras valokuva tähän asti. Päätät aiemmasta myöhemmin
import-group-undecided = Päättämätön
import-group-skip-rest = Ohita loput
import-group-skip-rest-hint = Tuo vain tämän ryhmän paras valokuva ja ne, jotka säilytit
import-group-keep-rest = Säilytä loput
import-group-keep-rest-hint = Säilytä kaikki tämän ryhmän valokuvat, joista et ole päättänyt
import-group-undo = Kumoa
import-group-undo-hint = Ota viimeisin päätös takaisin (Ctrl+Z tai Cmd+Z Macilla)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Terävämpi
import-sharpest-hint = Selvästi terävämpi kuin tämän ryhmän muut valokuvat. Tarkista kasvot itse, koska myös terävä tausta lasketaan
import-group-identical-hint = Vain yksi näistä tiedostoista tuodaan, ellet säilytä useampia
import-groups-all-decided = Olet päättänyt kaikista ryhmistä
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Lookit
develop-tab-light = Valo
develop-tab-color = Väri
develop-tab-detail = Yksityiskohdat
develop-tab-mask = Maski
develop-tab-lens = Objektiivi
develop-tab-crop = Rajaus
develop-tab-history = Historia
develop-tab-looks-help = Kameraprofiili, lookit ja esiasetukset
develop-tab-light-help = Valotus, kontrasti ja käyrät
develop-tab-color-help = Valkotasapaino, kylläisyys, mustavalkoinen, yksittäiset värit ja värimäärittely
develop-tab-detail-help = Terävöitys, kohinanpoisto, ihon tasoitus, vignetointi ja rakeisuus
develop-tab-mask-help = Peittävyys, sekoitustila ja valitun tason alue
develop-tab-lens-help = Korjaa vääristymä, värireunukset ja tummat kulmat
develop-tab-crop-help = Rajaa, suorista, korjaa perspektiivi, kierrä tai käännä valokuva
develop-tab-history-photo-help = Tilannevedokset, muokkausvaiheet ja valokuvan tiedot

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Tiedot
develop-info-file = Tiedosto
develop-info-format = Muoto
develop-info-size = Koko
develop-info-cropped = Rajattu
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Kohokohdat enintään { $stops } askelta valkoisen yläpuolella
develop-info-taken = Otettu
develop-info-camera = Kamera
develop-info-lens = Objektiivi
develop-info-focal-length = Polttoväli
develop-info-aperture = Aukko
develop-info-iso = ISO
develop-info-shutter = Suljinaika
develop-info-location = Sijainti
develop-info-focus-area = Tarkennusalue
develop-info-focus-distance = Tarkennusetäisyys

# Develop history panel chrome.
develop-history-snapshot-name-hint = Tilannevedoksen nimi
develop-history-new-snapshot = Uusi tilannevedos
develop-history-rename-snapshot = Nimeä tilannevedos uudelleen
develop-history-snapshots-section = Tilannevedokset
develop-history-steps-section = Vaiheet

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Muokkaamaton
develop-history-first-edits = Ensimmäiset muokkaukset
develop-history-back = Takaisin aiempaan vaiheeseen
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } muutos
   *[other] { $count } muutosta
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Kameraprofiili
develop-history-part-ai-noise-removal = AI-kohinanpoisto
develop-history-part-repair = Korjaus
develop-history-part-lens-correction = Objektiivikorjaus
develop-history-part-crop = Rajaus
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Kohinanpoisto
    [skin] Iho
    [white-balance] Valkotasapaino
    [light] Valo
    [curves] Käyrät
    [mixer] Värimikseri
    [black-white] Mustavalkoinen
    [color] Väri
    [grading] Värimäärittely
    [sharpening] Terävöitys
    [vignette] Vignetointi
   *[grain] Rakeisuus
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Valotus
    [brightness] Kirkkaus
    [contrast] Kontrasti
    [highlights] Kohokohdat
    [shadows] Varjot
    [whites] Valkoiset
   *[blacks] Mustat
}
# { $name } is the raw look name.
develop-history-part-look = Look “{ $name }”
develop-history-part-no-look = Ei lookia
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Lisää “{ $name }”
develop-history-part-layer-added-count = { $count ->
    [one] Lisää { $count } taso
   *[other] Lisää { $count } tasoa
}
develop-history-part-layer-removed-one = Poista “{ $name }”
develop-history-part-layer-removed-count = { $count ->
    [one] Poista { $count } taso
   *[other] Poista { $count } tasoa
}
develop-history-part-layers-changed = Tasot
develop-history-part-layer-one = Taso “{ $name }”
develop-history-part-layer-order = Tasojen järjestys

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Tasot
develop-variant-original = Alkuperäinen
develop-variant-copy = Kopio { $number }
develop-variant-new-copy = Uusi virtuaalikopio
develop-variant-new-copy-hint = Muokkaa samaa valokuvaa toisella tavalla. Tiedostoa ei kopioida
develop-status-variant-created = Virtuaalikopio { $number } luotu
develop-error-variant-create = Virtuaalikopion luominen epäonnistui: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Näytetään: Alkuperäinen
   *[copy] Näytetään: Kopio { $number }
}
develop-error-variant-open = Kopion avaaminen epäonnistui: { $technical-details }
develop-error-histogram = Histogrammin laskeminen epäonnistui: { $technical-details }
develop-no-photo-open = Ei avattua valokuvaa
develop-background-title = Tausta
develop-background-hint = Muuttaa koko valokuvan. Lisää taso muuttaaksesi osan siitä.
develop-dust-repair-count = { $count ->
    [one] { $count } korjaus
   *[other] { $count } korjausta
}
develop-error-preview-update = Esikatselun päivittäminen epäonnistui: { $technical-details }
develop-error-preview-before-update = Ennen-näkymän päivittäminen epäonnistui: { $technical-details }
develop-error-mask-edit = Maskin muokkaaminen epäonnistui: { $technical-details }
develop-status-no-mixer-color = Ei muutettavaa väriä. Napsauta jotain vähemmän harmaata
develop-error-mixer-color-pick = Värimikserin värin valinta epäonnistui: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Punainen valittu värimikserissä
    [orange] Oranssi valittu värimikserissä
    [yellow] Keltainen valittu värimikserissä
    [green] Vihreä valittu värimikserissä
    [aqua] Turkoosi valittu värimikserissä
    [blue] Sininen valittu värimikserissä
    [purple] Violetti valittu värimikserissä
   *[magenta] Magenta valittu värimikserissä
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Tämä valokuva näyttää erilaiselta siellä, missä sitä muokattiin. Ei tällä tietokoneella: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Valitse harmaa
develop-wb-pick-gray-hint = Napsauta valokuvassa jotain, jonka pitäisi olla harmaata
develop-wb-kelvin = Kelvin
develop-wb-presets = Esiasetukset:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Päivänvalo
    [cloudy] Pilvinen
    [shade] Varjo
    [tungsten] Hehkulamppu
    [fluorescent] Loisteputki
    [flash] Salama
   *[other] { $name }
}
develop-wb-temperature = Lämpötila
develop-wb-tint = Sävy
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Punainen
    [green] Vihreä
   *[blue] Sininen
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Poista piste
develop-curve-remove-point-hint = Napsauta käyrää lisätäksesi tai valitaksesi pisteen
develop-mixer-not-used-bw = Ei käytössä mustavalkoisessa
develop-sharpening-amount = Määrä
develop-sharpening-radius = Säde
develop-sharpening-threshold = Kynnys
develop-sharpening-hint = Säde: yksityiskohtien koko. Kynnys: jättää huomiotta kohinan ja tasaiset alueet.
develop-noise-luminance = Luminanssi
develop-noise-keep-detail = Säilytä yksityiskohdat
develop-noise-color = Väri
develop-skin-smoothness = Sileys
develop-skin-even-color = Tasainen väri
develop-skin-keep-pores = Säilytä ihohuokoset
develop-skin-size = Koko
develop-skin-hint = Tasolle, joka valitsee ihon. Tasainen väri: heikentää punaisia alueita. Koko: valokuvan suurimman epätasaisuuden levyys, noin näppylän levyinen.
develop-vignette-amount = Määrä
develop-vignette-midpoint = Keskipiste
develop-vignette-roundness = Pyöreys
develop-vignette-feather = Pehmennys
develop-vignette-hint = Keskipiste: etäisyys keskustasta. Pyöreys: vasemmalla suorakaide, oikealla ympyrä. Pehmennys: kuinka pehmeä reuna on.
develop-grain-amount = Määrä
develop-grain-size = Koko
develop-grain-roughness = Karheus
develop-grain-hint = Zoomaa 100 %:iin arvioidaksesi sitä. Pienet kuvat näyttävät sitä vähemmän.
develop-color-vibrance = Vibranssi
develop-color-saturation = Kylläisyys
develop-slider-reset-hint = Palauta kaksoisnapsauttamalla

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Punainen
    [orange] Oranssi
    [yellow] Keltainen
    [green] Vihreä
    [aqua] Turkoosi
    [blue] Sininen
    [purple] Violetti
   *[magenta] Magenta
}
develop-pick-from-photo = Valitse valokuvasta
develop-mixer-pick-hint = Napsauta valokuvan väriä valitaksesi sen tähän
develop-mixer-hue = Värisävy
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Vasen: enemmän { $before ->
    [red] punaista
    [orange] oranssia
    [yellow] keltaista
    [green] vihreää
    [aqua] turkoosia
    [blue] sinistä
    [purple] violettia
   *[magenta] magentaa
}. Oikea: enemmän { $after ->
    [red] punaista
    [orange] oranssia
    [yellow] keltaista
    [green] vihreää
    [aqua] turkoosia
    [blue] sinistä
    [purple] violettia
   *[magenta] magentaa
}.
develop-mixer-saturation = Kylläisyys
develop-mixer-luminance = Luminanssi
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Varjot
    [midtones] Keskisävyt
   *[highlights] Kohokohdat
}
develop-grading-wheel-hint = Vedä kiekossa lisätäksesi värin. Kaksoisnapsautus poistaa sen
develop-grading-hue = Värisävy
develop-grading-saturation = Kylläisyys
develop-grading-luminance = Luminanssi
develop-grading-blending = Sekoitus
develop-grading-balance = Tasapaino
develop-grading-hint = Sekoitus: kuinka paljon sävyt menevät päällekkäin. Tasapaino: vasen laskee useammat sävyt varjoiksi, oikea kohokohdiksi.
develop-bw-remove-color = Poista väri
develop-bw-remove-color-hint = Värimäärittely toimii edelleen, esimerkiksi sepialle
develop-bw-filter = Suodatin
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Ei mitään
    [yellow] Keltainen
    [orange] Oranssi
    [red] Punainen
    [green] Vihreä
    [blue] Sininen
   *[other] { $name }
}
develop-bw-filter-custom = Mukautettu
develop-bw-filter-hint = Kuin värillinen suodatin objektiivin edessä

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Napsauta valokuvan väriä siirtääksesi alueen sinne
develop-hue-wheel-hint = Vedä alue toisten värien päälle, sen sivuja leventääksesi sitä ja sen käyriä valitaksesi värien kylläisyyden.{ "\u000A" }Harmaa on keskellä. Napsauta ulkopuolelle siirtääksesi alueen sinne
develop-hue-hue = Värisävy
develop-hue-width = Leveys
develop-hue-least-saturated = Vähiten kylläinen
develop-hue-most-saturated = Eniten kylläinen
develop-hue-smoothness = Pehmeys
develop-error-hue-pick = Värin valinta epäonnistui: { $technical-details }
develop-status-hue-gray = Tämä on harmaa. Napsauta jotain värillistä

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Valkotasapainon valinta epäonnistui: { $technical-details }
develop-status-grey-too-dark = Liian tumma, jotta väri erottuisi. Napsauta vaaleampaa harmaata
develop-status-grey-too-bright = Liian kirkas, joten väri häviää. Napsauta tummempaa harmaata
develop-status-grey-out-of-range = Tämä väri on liian voimakas muuttuakseen harmaaksi. Valkotasapaino on äärirajallaan
develop-status-grey-set = Valkotasapaino asetettu
develop-grey-hint-too-dark = Liian tumma
develop-grey-hint-too-bright = Liian kirkas
develop-grey-hint-gray = Jo harmaa
develop-grey-hint-colorful = Liian värikäs
develop-grey-hint-click = Napsauta tehdäksesi harmaaksi

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Napsauta vaihtaaksesi värien ja kirkkauden välillä
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Napsauta vaihtaaksesi värien ja kirkkauden välillä{ "\u000A" }Kirkkaan viivan oikealla puolella: valkoista kirkkaammat kohokohdat, enintään { $stops ->
    [one] { $stops } askel
   *[other] { $stops } askelta
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Varjot
   *[highlights] Kohokohdat
} { $percent }
develop-histogram-clipping-shadows-hint = Varjot: osa valokuvasta, jossa yksityiskohdat ovat kadonneet ainakin yhdessä värikanavassa
develop-histogram-clipping-highlights-hint = Kohokohdat: osa valokuvasta, jossa yksityiskohdat ovat kadonneet ainakin yhdessä värikanavassa
develop-histogram-clipping-highlights-hdr-hint = Kohokohdat: osa valokuvasta, joka on kirkkaampi kuin tämä näyttö voi näyttää

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = AI-kohinanpoisto
develop-denoise-toggle-hint = Vähässä valossa otetuille valokuville. Tämän tietokoneen neuroverkko poistaa kohinan ja säilyttää yksityiskohdat. Valokuvaa ei lähetetä minnekään
develop-denoise-amount = Määrä
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Kohinaa poistetaan… { $percent } %
develop-error-denoise = Kohinan poistaminen epäonnistui: { $technical-details }
develop-status-denoise-fallback = Kohina poistettu ilman näytönohjainta, mikä on hitaampaa ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Vaalenna ja tummenna
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Vaalenna
   *[burn] Tummenna
}
develop-dodge-burn-dodge-hint = Vaalenna valokuvan osia
develop-dodge-burn-burn-hint = Tummenna valokuvan osia
develop-dodge-burn-change-label = Muutos
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Kaikki sävyt
    [shadows] Varjot
    [midtones] Keskisävyt
   *[highlights] Kohokohdat
}
develop-dodge-burn-tones-hint = Mitkä osat reagoivat muokkaamattoman valokuvan kirkkauden mukaan
develop-dodge-burn-hint = Maalaa kohtaa uudelleen vahvistaaksesi vaikutusta. Alt poistaa osan siitä.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Uusi profiili väritaulusta…
develop-chart-new-profile-hint = Tee kamerallesi profiili valokuvasta, jossa on 24 ruudun väritaulu, esimerkiksi Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Väritaulua ei löytynyt. Siirrä kulmat sen ruutuihin
develop-error-chart-search = Väritaulun etsiminen epäonnistui: { $technical-details }
develop-chart-title = Profiili väritaulusta
develop-chart-searching = Etsitään taulua…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Keskimääräinen väriero tässä valokuvassa: { $before } ilman profiilia ja { $after } profiilin kanssa
develop-chart-difference-hint = Mitattu 24 ruudusta valkotasapaino korjattuna (CIEDE2000). Noin 1 on tuskin näkyvissä
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ Kameran valkotasapaino ei sovi tähän valoon. Jos asetat sen kamerassa ja otat valokuvat uudelleen, ero voi olla { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ Taulu ei ole tässä kohdassa. Siirrä kulmat 24 väriruudun kulmiin
    [too-bright] ⚠ Valkoinen ruutu on liian kirkas mitattavaksi. Ota valokuva vähemmällä valotuksella
    [too-dark] ⚠ Taulu on liian tumma. Ota valokuva suuremmalla valotuksella
    [unusable] ⚠ Mikään profiili ei sovi näihin väreihin. Ota valokuva tasaisessa valossa ilman heijastuksia
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Siirrä kulmat 24 väriruudun kulmiin
develop-chart-name = Nimi
develop-chart-set-wb = Aseta valkotasapaino
develop-chart-set-wb-hint = Tekee harmaista ruuduista harmaita tässä valokuvassa
develop-chart-set-exposure = Aseta valotus
develop-chart-set-exposure-hint = Antaa harmaille ruuduille niiden heijastaman valon, 18 % keskiharmaalle
develop-chart-make-profile = Tee profiili
develop-chart-find-again = Etsi uudelleen
# { $name } is the raw made-profile name.
develop-chart-profile-made = Profiili “{ $name }” tehty. Voit kopioida sen muihin valokuviin tässä valossa
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Profiilin tekeminen epäonnistui: Taulu ei ole tässä kohdassa. Siirrä kulmat 24 väriruudun kulmiin
    [too-bright] Profiilin tekeminen epäonnistui: Valkoinen ruutu on liian kirkas mitattavaksi. Ota valokuva vähemmällä valotuksella
    [too-dark] Profiilin tekeminen epäonnistui: Taulu on liian tumma. Ota valokuva suuremmalla valotuksella
    [unusable] Profiilin tekeminen epäonnistui: Mikään profiili ei sovi näihin väreihin. Ota valokuva tasaisessa valossa ilman heijastuksia
   *[other] Profiilin tekeminen epäonnistui: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Profiilin tekeminen epäonnistui: { $technical-details }

# Develop presets, layer templates, and shared camera-profile text. Preset,
# template, and profile names, camera names, paths, and diagnostics are raw
# values and stay verbatim. The *-kind arguments are stable select keys
# ("zero"/"nonzero"), so each status is one complete message whose clauses a
# translation can reorder; no preformatted count or translated clause is
# embedded in a cached status.

# Shared camera-profile presentation (develop/profile_text.rs). { $profile } is
# a stable select key; { $name } is the raw stored name, shown verbatim by the
# file branch so an imported profile is never mislabeled as a built-in one.
develop-profile-name = { $profile ->
    [standard] Standardi
    [neutral] Neutraali
    [flat] Tasainen
    [linear] Lineaarinen
    [embedded] Valokuvasta
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] Kameralle sopivat värit ja kontrasti
    [neutral] Vähemmän kontrastia, enemmän yksityiskohtia tummilla ja kirkkailla alueilla
    [flat] Vähän kontrastia, lähtökohta omille muokkauksille
    [linear] Valo sellaisena kuin se mitattiin, näyttää tummalta
    [embedded] Kameran tai toisen sovelluksen tallentama profiili
   *[file] Tuotu profiili
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Tuotu profiili kameralle { $camera }
   *[any] Tuotu profiili mille tahansa kameralle
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Kopioi muokkaukset
develop-copy-edits-hint = Kopioi tämän valokuvan säädöt, lookin ja kameraprofiilin. Ei sen tasoja, rajausta, objektiivikorjausta eikä korjauksia
develop-paste-edits = Liitä muokkaukset
develop-paste-edits-hint = Käytä kopioituja säätöjä tähän valokuvaan
develop-paste-edits-disabled-hint = Kopioi ensin toisen valokuvan muokkaukset
develop-paste-edits-hint-selection = Käytä kopioituja muokkauksia kaikkiin valittuihin valokuviin
develop-paste-edits-disabled-hint-selection = Kopioi ensin valokuvan muokkaukset
develop-paste-repairs = Liitä korjaukset
develop-use-preset-menu = Käytä esiasetusta
develop-reset-edits = Palauta muokkaukset…
develop-camera-profile-menu = Kameraprofiili
develop-camera-profile-disabled-hint = Vain RAW-valokuvilla on kameraprofiili
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = Kopioitu { $count ->
    [one] { $count } asetus
   *[other] { $count } asetusta
}
develop-status-nothing-to-copy = Tässä valokuvassa ei ole kopioitavia säätöjä
develop-error-copy-edits = Säätöjen kopioiminen epäonnistui: { $technical-details }
develop-status-nothing-to-paste = Ei mitään liitettävää. Kopioi ensin valokuvan muokkaukset
develop-error-change-edits = Muokkausten muuttaminen epäonnistui: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Tarkistetaan kameraprofiili: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}…
develop-error-check-profile = Kameraprofiilin tarkistaminen epäonnistui: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = Liitetty { $settings ->
    [one] { $settings } asetus
   *[other] { $settings } asetusta
} { $changed ->
    [one] { $changed } valokuvaan
   *[other] { $changed } valokuvaan
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } valokuva
       *[other] { $unfit } valokuvaa
    } ei voi käyttää kameraprofiilia
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } valokuva
       *[other] { $failed } valokuvaa
    } epäonnistui
}
develop-status-profile-used = Kameraprofiilia “{ $name }” käytetty { $changed ->
    [one] { $changed } valokuvaan
   *[other] { $changed } valokuvaan
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } valokuva
       *[other] { $unfit } valokuvaa
    } ei voi käyttää kameraprofiilia
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } valokuva
       *[other] { $failed } valokuvaa
    } epäonnistui
}
develop-status-preset-used = Muokattiin esiasetuksella “{ $name }” { $changed ->
    [one] { $changed } valokuva
   *[other] { $changed } valokuvaa
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } valokuva
       *[other] { $unfit } valokuvaa
    } ei voi käyttää kameraprofiilia
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } valokuva
       *[other] { $failed } valokuvaa
    } epäonnistui
}
develop-status-reset = Palautettiin { $changed ->
    [one] { $changed } valokuva
   *[other] { $changed } valokuvaa
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } valokuva
       *[other] { $unfit } valokuvaa
    } ei voi käyttää kameraprofiilia
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } valokuva
       *[other] { $failed } valokuvaa
    } epäonnistui
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Mitään ei muuttunut. Valokuvat näyttävät jo tuolta
   *[nonzero] Mitään ei muuttunut. { $unfit ->
        [one] { $unfit } valokuva
       *[other] { $unfit } valokuvaa
    } ei voi käyttää kameraprofiilia
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } valokuva
       *[other] { $failed } valokuvaa
    } epäonnistui
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Palautetaanko { $count ->
    [one] { $count } valokuvan muokkaukset
   *[other] { $count } valokuvan muokkaukset
}?
develop-reset-text = Säädöt, tasot, rajaus ja korjaukset poistetaan. Kehityksen historia säilyttää kunkin valokuvan aiemmat muokkaukset.
develop-reset-accept = Palauta muokkaukset

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Esiasetukset
develop-save-as-preset = Tallenna esiasetukseksi…
develop-save-as-preset-hint = Tallenna säädöt ja look käytettäväksi muissa valokuvissa
develop-save-as-preset-disabled-hint = Tässä valokuvassa ei ole tallennettavia säätöjä
develop-rename-or-delete = Nimeä uudelleen tai poista…
develop-no-presets = Ei tallennettuja esiasetuksia
develop-save-preset-title = Tallenna esiasetukseksi
develop-preset-name-hint = Nimi
develop-preset-replace-warning = Tämä korvaa samannimisen esiasetuksen
develop-action-save = Tallenna
develop-action-replace = Korvaa
develop-action-rename = Nimeä uudelleen
develop-action-delete = Poista
develop-action-close = Sulje
develop-action-import = Tuo…
develop-action-export = Vie…
develop-action-export-all = Vie kaikki…
# { $name } is the raw preset name.
develop-status-preset-saved = Esiasetus “{ $name }” tallennettu
# { $name } is the raw new preset name.
develop-status-preset-renamed = Esiasetus nimetty uudelleen: “{ $name }”
develop-status-preset-name-taken = Samanniminen esiasetus on jo olemassa
develop-error-preset-rename = Esiasetuksen uudelleennimeäminen epäonnistui: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Esiasetus “{ $name }” poistettu
develop-error-import-presets-save = Tuontiesiasetusten tallentaminen epäonnistui: { $technical-details }
develop-error-presets-save = Esiasetusten tallentaminen epäonnistui: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } asetus
   *[other] { $count } asetusta
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Mitään ei ole tallennettu
develop-rename-disabled-hint = Anna nimi, jota ei vielä ole käytössä

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Lisää tasomallipohja
develop-templates-menu = Mallipohjat
develop-templates-menu-hint = Käytä samoja tasoja useissa valokuvissa
develop-no-templates = Ei vielä mallipohjia
develop-save-as-template = Tallenna mallipohjaksi…
develop-save-as-template-hint = Tallenna tasot maskkeineen käytettäväksi muissa valokuvissa
develop-save-as-template-disabled-hint = Tässä valokuvassa ei ole tasoja
develop-manage-templates = Hallitse mallipohjia…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Lisää { $count ->
    [one] { $count } taso
   *[other] { $count } tasoa
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } taso
   *[other] { $count } tasoa
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Tämä maski on maalattu toista valokuvaa varten. Tarkista, sopiiko se
    [found-subject] Alue on haettu uudelleen tässä valokuvassa. Tarkista, onko alue oikea
   *[missing-subject] Mitään sopivaa ei löytynyt tästä valokuvasta, joten taso on piilotettu. Valitse sen alue ja näytä sitten taso
}.{ "\u000A" }Napsauta poistaaksesi tämän merkin.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = Lisättiin { $added ->
    [one] { $added } taso
   *[other] { $added } tasoa
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } taso ilman vastaavaa aluetta on piilotettu
       *[other] { $missing } tasoa ilman vastaavaa aluetta ovat piilotettu
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Tarkista ⚠-merkityt maskit
}
develop-layer-templates-title = Tasomallipohjat
# { $name } is the raw template name.
develop-status-template-saved = Mallipohja “{ $name }” tallennettu
# { $name } is the raw new template name.
develop-status-template-renamed = Mallipohja nimetty uudelleen: “{ $name }”
# { $name } is the raw deleted template name.
develop-status-template-deleted = Mallipohja “{ $name }” poistettu
develop-status-no-layers-to-save = Ei tallennettavia tasoja
develop-error-template-save = Mallipohjan tallentaminen epäonnistui: { $technical-details }
develop-error-templates-save = Mallipohjien tallentaminen epäonnistui: { $technical-details }
develop-error-templates-import = Tasomallipohjien tuonti epäonnistui: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = Tuotiin { $count ->
    [one] { $count } mallipohja
   *[other] { $count } mallipohjaa
} polusta { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Päällekkäiset nimet muutettu; lopulliset nimet: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Tarkista ⚠-merkityt maskit käytön jälkeen
}
develop-status-template-gone = Mallipohjaa ei ole enää tallennettu
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = Vietiin { $count ->
    [one] { $count } mallipohja
   *[other] { $count } mallipohjaa
} kohteeseen { $path }
develop-error-templates-export = Tasomallipohjien vienti epäonnistui: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Lisätään “{ $name }”…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Lisätään “{ $name }” { $count ->
    [one] { $count } valokuvaan
   *[other] { $count } valokuvaan
}…
develop-error-add-layers = Tasojen lisääminen epäonnistui: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Lisättiin tasoja { $changed ->
    [one] { $changed } valokuvaan
   *[other] { $changed } valokuvaan
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Tarkista { $check ->
        [one] { $check } valokuvan
       *[other] { $check } valokuvan
    } ⚠-merkityt maskit Kehityksessä
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } valokuva
       *[other] { $failed } valokuvaa
    } epäonnistui
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Tasomallipohjat
develop-save-template-title = Tallenna tasot mallipohjaksi
develop-template-name-hint = Nimi, esimerkiksi Muotokuva
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Vain valitut ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Koko pino ({ $count })
develop-template-masks-note = Maskit tallennetaan myös. Kohteet, henkilöt ja taivas haetaan uudelleen jokaisessa valokuvassa.
develop-template-replace-warning = Tämä korvaa samannimisen mallipohjan

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Korjaa objektiivi
develop-lens-correct-hint = Poista käytöstä vertailua varten. Asetukset säilyvät.
develop-lens-profile-title = Profiili
develop-lens-manual-title = Manuaalinen
develop-lens-reset = Palauta
develop-lens-fringes-title = Värireunukset kirkkailla reunoilla
develop-lens-zoom-hint = Zoomaa 100 %:iin arvioidaksesi.
develop-lens-applies-hint = Koskee koko valokuvaa, ennen kaikkia tasoja.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Vääristymä
develop-lens-corners = Kulmat
develop-lens-red-cyan = Punainen / syaani
develop-lens-blue-yellow = Sininen / keltainen
develop-lens-purple = Violetti
develop-lens-green = Vihreä
develop-lens-use-profile = Käytä objektiiviprofiilia
develop-lens-use-profile-hint = Lensfunista, tuodusta XML-profiilista tai itse valokuvasta
develop-lens-choose = Valitse objektiivi…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Tuo Lensfun XML- tai XML.GZ-objektiiviprofiileja
develop-lens-source-database = Tietokanta
develop-lens-source-database-hint = Lensfunista tai tuomastasi profiilista
develop-lens-source-embedded = Valokuvasta
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Kameran valokuvaan tallentama
# { $name } is the raw detected lens name.
develop-lens-found = Löytyi: { $name }
develop-lens-photo-contains-profile = Valokuva sisältää profiilin.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Ei löytynyt varmasti: { $lens }
   *[unknown] Valokuva ei sisällä objektiivin nimeä.
}
develop-lens-finished-photo-hint = Monet kamerat korjaavat valmiita valokuvia jo itse. Tarkista ensin suorat linjat.
develop-lens-search-hint = Hae, esimerkiksi: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (tuotu)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Objektiivia ei löytynyt
    [some] { $count } löytyi
   *[capped] Näytetään { $shown } { $count }:sta
}
develop-lens-focal-length-hint = Polttoväli
develop-lens-aperture-hint = Aukko. Tarvitaan tummien kulmien korjaamiseen
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] Valokuva ei sisällä tätä tai se ei ole tunnetussa muodossa
   *[database] Ei mitattu tälle objektiiville
}
develop-lens-remove-fringes = Poista värireunukset
develop-error-lens-correction = Tätä objektiivikorjausta ei voi käyttää: { $technical-details }
develop-status-lens-profile-unusable = Tätä objektiiviprofiilia ei voi käyttää tässä valokuvassa
develop-error-lens-profiles-import = Objektiiviprofiilien tuonti epäonnistui: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun-XML-profiilit
develop-status-lens-profile-already-imported = Tämä objektiiviprofiilitiedosto on jo tuotu
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = Tuotiin { $added ->
    [one] { $added } objektiiviprofiili
   *[other] { $added } objektiiviprofiilia
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; uudelleennimetty " }“{ $old-1 }” → “{ $new-1 }”
    [two] { "; uudelleennimetty " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”
    [three] { "; uudelleennimetty " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”
   *[more] { "; uudelleennimetty " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”, ja { $more } lisää
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Kameraprofiili
develop-look-profile-label-hint = Miten kameran mittaama valo muuttuu väreiksi
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Profiilia ei käytetä: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Käytä kameran { $camera } uusille valokuville
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Väri
    [film] Filmi
    [cinema] Elokuva
    [black-white] Mustavalkoinen
   *[imported] Tuotu
}
develop-look-empty-hint = Tuo väritaulukoita (.cube) käytettäväksi tässä.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Väritaulukot (.cube) ja kameraprofiilit (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ “{ $name }” ei ole käytössä: { $technical-details }
develop-look-amount = Määrä
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Ei mitään
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Lookit
   *[some] Lookit: { $name }
}
develop-look-remove-from-list = Poista luettelosta
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Poista “{ $name }” luettelosta. Valokuvat, jotka käyttävät sitä, pysyvät ennallaan, ja voit tuoda sen uudelleen
develop-error-look-previews = Lookien näyttäminen epäonnistui: { $technical-details }
develop-error-look-list-store = Look-luettelon tallentaminen epäonnistui: { $technical-details }
develop-error-look-import = Lookin tuonti epäonnistui: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Look “{ $name }” tuotu
    [profile-camera] Profiili “{ $name }” tuotu kameralle { $camera }
   *[profile] Profiili “{ $name }” tuotu
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Lookit ja kameraprofiilit

# The Layers panel, the area tools, the people tool, and the node view.
# Layer, group, and default names, retouch and effect names, look names, and
# diagnostics are raw values and stay verbatim. shape_name and parts_name
# keep their raw functional names for stored layer names; the display
# mappings here are presentation only. Unit-like readouts (exposure, opacity
# percent) and icons stay raw. The select arguments are stable keys, never
# display text.

# The layer stack, its toolbar, and the layer menu. Rename and Delete reuse
# develop-action-rename and develop-action-delete; "No photo is open" reuses
# develop-no-photo-open; "Background" reuses develop-background-title.
develop-layers-add-menu = + Taso
develop-layers-add-question = Mitä aluetta sen pitäisi muuttaa?
develop-layers-whole-photo = Koko valokuva
develop-layers-add-menu-hint = Lisää taso kaikilla säädöillä koko valokuvaa tai sen osaa varten
develop-layers-action-group = Ryhmittele
develop-layers-action-duplicate = Monista
develop-layers-action-ungroup = Poista ryhmitys
develop-layers-save-as-template = Tallenna mallipohjaksi…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Ryhmittele valitut tasot
develop-layers-duplicate-hint = Monista valitut tasot
develop-layers-delete-hint = Poista valitut tasot
develop-layers-select-first-hint = Valitse ensin taso
develop-layers-nodes-toggle = Solmut
develop-layers-nodes-toggle-hint = Näytä tasot ja maskit yhdistettyinä solmuina, jotta voit siirtää maskeja tasojen välillä
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Säädä koko valokuvaa
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Näytä tai piilota
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Näytä tämän ryhmän tasot
   *[expanded] Piilota tämän ryhmän tasot
}
develop-layers-color-tag-hint = Vaihda väri
develop-layers-move-down-hint = Siirrä alas
develop-layers-move-up-hint = Siirrä ylös
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Kaksoisnapsauta nimetäksesi uudelleen, napsauta hiiren kakkospainikkeella saadaksesi lisää vaihtoehtoja.{ "\u000A" }{ $modifiers }+click ja Shift+click valitsevat useita tasoja.
develop-layers-opacity = Peittävyys
develop-layers-blend-mode = Sekoitustila
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Ryhmä, jossa on { $count ->
    [one] { $count } taso
   *[other] { $count } tasoa
}
develop-layers-add-for = Lisää taso kohteelle

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Alue
develop-layers-add-area-hint = Lisää alue tämän tason maskiin
develop-layers-show-mask = Näytä maski
develop-layers-show-mask-hint = Väritä maskattu alue punaiseksi. Tasot, joissa ei ole muutoksia, näyttävät sen aina
develop-layers-whole-photo-mask-note = Taso muuttaa koko valokuvan.
develop-layers-edit-mask-hint = Muokkaa tätä maskia
develop-layers-remove-hint = Poista
develop-layers-feather = Pehmennys
develop-layers-edge-smoothness = Reunan sileys
develop-layers-edge-smoothness-hint = Ohita kohina ja hieno tekstuuri kirkkaus- ja värialueilla
develop-layers-density = Tiheys
develop-layers-invert = Invertoi
develop-layers-linear-gradient-note = Vedä kahvoja valokuvassa. Täysi vaikutus alkaa vihreästä.
develop-layers-radial-gradient-note = Vedä kahvoja valokuvassa: vihreä siirtää, punainen muuttaa kokoa, sininen kiertää.
develop-layers-brush-paint = Maalaa
develop-layers-brush-paint-hint = Lisää maskiin
develop-layers-brush-erase = Pyyhi
develop-layers-brush-erase-hint = Poista maskista (tai pidä Alt pohjassa maalattaessa)
develop-layers-brush-clear = Tyhjennä
develop-layers-darkest = Tummin
develop-layers-brightest = Vaalein
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Sileys
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Poimi valokuvasta
develop-layers-pick-luminance-hint = Napsauta valokuvan kohtaa valitaksesi sen kirkkauden
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Valittu värin perusteella. Jos jotain puuttuu, piirrä toinen laatikko Kohde-työkalulla tai maalaa siveltimellä.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Jos jotain puuttuu tai on liikaa, lisää siveltimellä.
develop-layers-brush-size = Koko
develop-layers-brush-hardness = Kovuus
develop-layers-brush-strength = Voimakkuus
develop-layers-pen-pressure = Kynän paine
develop-layers-brush-note = Vedä valokuvassa maalataksesi. [ ja ] muuttavat koon.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Napsauta poistaaksesi
develop-areas-pick-color-hint = Napsauta valokuvan väriä. Shift+click lisää toisen värin.
develop-areas-tolerance = Toleranssi
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] Kameran JPEG
    [before] Ennen
    [guides] Piirrä viivoja reunoja pitkin, joiden pitäisi olla pysty- tai vaakasuoria
    [repair] Napsauta pilkkua tai punasilmää tai maalaa sen päälle
    [brush-dodge] Maalaa vaalentaaksesi. Alt palauttaa
    [brush-burn] Maalaa tummentaaksesi. Alt palauttaa
    [brush] Maalaa. Alt pyyhkii
    [linear] Vedä täydestä vaikutuksesta siihen kohtaan, jossa se loppuu
    [radial] Vedä keskustasta reunaan
    [luminance] Napsauta kirkkautta valitaksesi
    [range-color] Napsauta väriä valitaksesi. Shift+click lisää toisen värin
    [hue] Napsauta väriä tai valitse se väriympyrästä
    [subject] Vedä laatikko koko kohteen ympärille
    [mixer-color] Napsauta muutettavaa väriä
    [grey] Napsauta jotain, jonka pitäisi olla harmaa
   *[color-chart] Siirrä kulmat 24 värikentän nurkkiin
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Koko henkilö
    [head] Pää
    [hair] Hiukset
    [clothes] Vaatteet
    [face-skin] Kasvojen iho
    [body-skin] Vartalon iho
    [eyes] Silmät
    [irises] Iirikset
    [eyebrows] Kulmakarvat
    [lips] Huulet
   *[teeth] Hampaat
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Vaatteet ja se, mitä hän kantaa
    [head] Hiukset, kasvot, hatut ja silmälasit, ilman kaulaa
    [hair] Myös parrat, jos ne ovat pitkät
    [clothes] Kaikki, mitä he pitävät päällään
    [face-skin] Ilman silmiä, kulmakarvoja ja suuta, esimerkiksi ihon tasoittamiseksi
    [body-skin] Kaula, käsivarret, kädet ja jalat
    [eyes] Kaikki molempien silmien luomien välissä
    [irises] Molempien silmien värillinen osa pupilleineen
    [eyebrows] Molemmat kulmakarvat
    [lips] Ilman suun sisäosaa
   *[teeth] Avoimen suun sisäosa
}
# Also the "People" menu button of the layers panel.
develop-people-name = Henkilöt
develop-people-retouch-label = Retusointi
develop-people-remove-blemishes = Poista ihovirheet
develop-people-remove-blemishes-hint = Korjaa finnejä ja pieniä läiskiä kasvoilla. Voit sitten muuttaa jokaista korjausta
develop-people-remove-red-eyes = Poista punaiset silmät
develop-people-remove-red-eyes-hint = Tummenna salamavalon punaiset pupillit
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Tasoita iho
    [brighten-eyes] Kirkasta silmät
   *[whiten-teeth] Valkaise hampaat
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Lisää taso, joka tekee ihosta tasaisemman ja säilyttää huokoset. Muuta sitä Yksityiskohdat-välilehdellä
    [brighten-eyes] Lisää taso, joka tekee kaikista silmistä kirkkaammat ja selkeämmät
   *[whiten-teeth] Lisää taso, joka tekee hampaista vaaleammat ja vähemmän keltaiset
}
develop-people-choose = Valitse henkilöitä…
develop-people-choose-hint = Etsi tämän valokuvan henkilöt uudelleen, jotta voit valita vain osan heistä
develop-people-everyone = Kaikki
develop-people-everyone-hint = Valitse nämä osat kaikilta henkilöiltä
develop-people-person-hint = Valitse vain tämä henkilö. Napsauta muita lisätäksesi heidät
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Henkilö { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Solmut
develop-nodes-photo = Valokuva
develop-nodes-look = Look
develop-nodes-result = Tulos
develop-nodes-mask = Maski
develop-nodes-drag-layer-hint = Vedä se toisen tason päälle muuttaaksesi järjestystä
develop-nodes-drag-mask-hint = Vedä se toiselle tasolle käyttääksesi sitä siellä. Jos sillä on maski, ne vaihdetaan keskenään
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } taso
   *[other] { $count } tasoa
}
develop-nodes-mask-empty = Tyhjä
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Normaali
    [multiply] Kerro
    [screen] Seula
    [overlay] Peitto
    [soft-light] Pehmeä valo
    [hard-light] Kova valo
    [color] Väri
    [luminosity] Luminanssi
    [hue] Värisävy
    [saturation] Kylläisyys
    [difference] Ero
    [lighter-color] Vaaleampi väri
   *[darker-color] Tummempi väri
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Lisää
    [subtract] Vähennä
   *[intersect] Leikkaus
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Lineaarinen liukuma
    [radial-gradient] Säteittäinen liukuma
    [brightness-range] Kirkkausalue
    [color-range] Värialue
    [color-wheel] Väriympyrä
    [brush] Sivellin
    [subject] Kohde
    [people] { $parts }
    [sky] Taivas
    [ai-subject] AI-kohde
   *[ai-sky] AI-taivas
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = Poistettu { $count ->
    [one] { $count } taso
   *[other] { $count } tasoa
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = Monistettu { $count ->
    [one] { $count } taso
   *[other] { $count } tasoa
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = Ryhmitetty { $count ->
    [one] { $count } taso
   *[other] { $count } tasoa
}
develop-status-group-dissolved = Ryhmä purettu
# { $name } is the raw name of the added layer.
develop-status-layer-added = Lisätty taso: { $name }
develop-status-looking-for-subject = Etsitään kohdetta…
develop-status-subject-selected = Kohde valittu. Paranna sitä useammilla laatikoilla tai siveltimellä
develop-status-looking-for-sky = Etsitään taivasta…
develop-status-sky-selected = Taivas valittu. Paranna sitä siveltimellä
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Etsitään henkilöitä…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Kasvoja ei löytynyt
    [one] Yksi kasvo löytyi
   *[many] { $count } kasvoa löytyi
}
develop-status-no-face-found = Kasvoja ei löytynyt. Tarkista, että oikeat kohteet on valittu
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Valittu: { $name }. Valitse lisää osia oikealla
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Vaihdettu molempien tasojen maskit keskenään
   *[moved] Siirretty maski toiselle tasolle
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Tasojen poistaminen epäonnistui: { $technical-details }
develop-error-layers-duplicate = Tasojen monistaminen epäonnistui: { $technical-details }
develop-error-layers-toggle = Tasojen kytkeminen epäonnistui: { $technical-details }
develop-error-layers-group = Tasojen ryhmittäminen epäonnistui: { $technical-details }
develop-error-layers-ungroup = Ryhmän purkaminen epäonnistui: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Tason kytkeminen epäonnistui: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Tason siirtäminen epäonnistui: { $technical-details }
develop-error-layer-color-tag = Väritunnisteen asettaminen epäonnistui: { $technical-details }
develop-error-layer-thumbnail = Tason pienoiskuvan luominen epäonnistui: { $technical-details }
develop-error-layer-rename = Tason uudelleennimeäminen epäonnistui: { $technical-details }
develop-error-layer-opacity = Peittävyyden asettaminen epäonnistui: { $technical-details }
develop-error-layer-blend-mode = Sekoitustilan asettaminen epäonnistui: { $technical-details }
develop-error-layer-adjustments = Säätöjen muuttaminen epäonnistui: { $technical-details }
develop-error-mask-combine = Yhdistämistilan asettaminen epäonnistui: { $technical-details }
develop-error-mask-remove = Maskin poistaminen epäonnistui: { $technical-details }
develop-error-mask-feather = Pehmennyksen asettaminen epäonnistui: { $technical-details }
develop-error-mask-edge-smoothness = Reunan sileyden asettaminen epäonnistui: { $technical-details }
develop-error-mask-density = Tiheyden asettaminen epäonnistui: { $technical-details }
develop-error-mask-invert = Maskin invertointi epäonnistui: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Maskin muuttaminen epäonnistui: { $technical-details }
develop-error-mask-clear-strokes = Vetojen tyhjentäminen epäonnistui: { $technical-details }
develop-error-mask-add = Maskin lisääminen epäonnistui: { $technical-details }
develop-error-layer-add = Tason lisääminen epäonnistui: { $technical-details }
develop-error-range-color-pick = Alueen värin poimiminen epäonnistui: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Ei mitään valittu: { $technical-details }
develop-error-nothing-changed = Ei mitään muutettu: { $technical-details }
develop-error-mask-move = Maskin siirtäminen epäonnistui: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Suhde
develop-crop-ratio-free = Vapaa
develop-crop-ratio-original = Alkuperäinen
develop-crop-swap = Vaihda
develop-crop-swap-hint = Vaihda leveys ja korkeus keskenään
develop-crop-straighten = Suorista
develop-crop-perspective-vertical = Pystysuora
develop-crop-perspective-horizontal = Vaakasuora
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Vasen
develop-crop-turn-left-hint = Käännä 90° vastapäivään
develop-crop-turn-right = ⟳ Oikea
develop-crop-turn-right-hint = Käännä 90° myötäpäivään
develop-crop-flip = Käännä
develop-crop-flip-hint = Vaihda vasen ja oikea keskenään
develop-crop-reset = Palauta
develop-crop-reset-hint = Näytä koko valokuva sellaisena kuin se otettiin
# Shared by the crop and the repair tool.
develop-done = Valmis
develop-crop-done-hint = Sulje rajaustyökalu (Enter)
develop-crop-straighten-by-lines = Suorista viivojen avulla
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Suora
    [vertical] Pystysuora
   *[full] Täysi
}
develop-crop-upright-hint = { $upright ->
    [level] Käännä vain valokuvaa sen sisältämien viivojen mukaan
    [vertical] Tee seinistä ja muista pystysuorista viivoista yhdensuuntaiset sen sisältämien viivojen mukaan
   *[full] Tee pysty- ja vaakasuorista viivoista yhdensuuntaiset sen sisältämien viivojen mukaan
}
develop-crop-draw-lines = Piirrä viivoja
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Piirrä reunoja pitkin, joiden pitäisi olla pysty- tai vaakasuoria. Yksi viiva kääntää valokuvan. Kaksi samaa lajia korjaa myös perspektiivin
develop-crop-remove-lines = Poista viivat
develop-crop-remove-lines-hint = Valokuva pysyy ennallaan
develop-status-crop-line-too-strong = Tämä viiva vaatisi liian voimakkaan korjauksen
develop-status-looking-for-lines = Etsitään viivoja…
develop-status-photo-straightened = Valokuva suoristettu

# The repair tool.
develop-error-repairs-place = Korjausten sijoittaminen epäonnistui: { $technical-details }
develop-error-repair-move = Korjauksen siirtäminen epäonnistui: { $technical-details }
develop-error-repair-source-move = Lähteen siirtäminen epäonnistui: { $technical-details }
develop-error-nothing-repaired = Ei mitään korjattu: { $technical-details }
develop-error-repair-delete = Korjauksen poistaminen epäonnistui: { $technical-details }
develop-status-repair-deleted = Korjaus poistettu
develop-error-repair-change = Korjauksen muuttaminen epäonnistui: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Korjaus { $number } / { $count }
develop-repair-new = Uudet korjaukset
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Paranna
    [clone] Kloonaa
   *[red-eye] Punasilmäisyys
}
develop-repair-kind-hint = { $kind ->
    [heal] Käytä toisen kohdan rakennetta sekä sen ympäristön väriä ja kirkkautta
    [clone] Kopioi toinen kohta sellaisenaan
   *[red-eye] Tummenna punainen pupilli. Kaikki muu ympyrän sisällä pysyy ennallaan
}
develop-repair-size = Koko
develop-repair-softness = Pehmeys
develop-repair-other-source = Toinen lähde
develop-repair-other-source-hint = Käytä toista kohtaa valokuvasta. Voit myös vetää valkoista ympyrää
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Poista tämä korjaus
develop-repair-delete-all = Poista kaikki
develop-error-repairs-delete = Korjausten poistaminen epäonnistui: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Poistettu { $count } korjausta
develop-repair-note = Korjaukset muuttavat valokuvaa kaikkien tasojen ja säätöjen alla.

# The repair search.
develop-repair-search-dust = Pöly
develop-repair-search-sensitivity = Herkkyys
develop-repair-search-dust-hint = Korjaa pieniä tummia läiskiä tasaisilla alueilla, esimerkiksi taivaalla
develop-repair-search-find-dust = Etsi pölyä
develop-repair-search-skin = Iho
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Korjaa finnejä ja pieniä läiskiä kasvoilla. Tummat luomet jäävät. Napsauta ympyrää muuttaaksesi tai poistaaksesi korjauksen
develop-repair-search-find-blemishes = Etsi ihovirheitä
develop-repair-search-eyes = Silmät
develop-repair-search-red-eyes-hint = Tummenna salamavalon punaiset pupillit. Korjataksesi yhden käsin valitse yllä Punasilmäisyys ja napsauta sitä
develop-repair-search-find-red-eyes = Etsi punaisia silmiä
develop-repair-search-all = Kaikki korjaukset
develop-repair-search-copy = Kopioi
develop-repair-search-copy-hint = Muita valokuvia varten, joissa on sama pöly. Liittääksesi useaan valokuvaan valitse ne kirjastossa ja napsauta yhtä niistä hiiren kakkospainikkeella
develop-repair-search-paste = Liitä
develop-repair-search-paste-hint = Korjaa kameran kennon samat kohdat tässä valokuvassa
develop-status-looking-for-dust = Etsitään pölyä…
develop-status-looking-for-blemishes = Etsitään ihovirheitä…
develop-status-looking-for-red-eyes = Etsitään punaisia silmiä…
develop-status-pasting-repairs = Liitetään korjauksia…
develop-status-no-repairs-to-copy = Ei mitään kopioitavaa. Punasilmäisyydet ovat eri kohdassa muissa valokuvissa
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Kopioitu { $count } korjaus
   *[other] Kopioitu { $count } korjausta
}
develop-error-repairs-find = Korjausten etsiminen epäonnistui: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Punaisia silmiä ei löytynyt
develop-status-no-red-eyes-found-with-outside = Punaisia silmiä ei löytynyt. { $outside } ei mahtunut tähän valokuvaan
develop-status-nothing-new-to-repair = Ei uutta korjattavaa
develop-status-nothing-new-to-repair-with-outside = Ei uutta korjattavaa. { $outside } ei mahtunut tähän valokuvaan
develop-status-repairs-added = { $count ->
    [one] Lisätty { $count } korjaus
   *[other] Lisätty { $count } korjausta
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Lisätty { $count } korjaus. { $outside } ei mahtunut tähän valokuvaan
   *[other] Lisätty { $count } korjausta. { $outside } ei mahtunut tähän valokuvaan
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Korjataan { $count } valokuva…
   *[other] Korjataan { $count } valokuvaa…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Korjausten liittäminen epäonnistui: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Korjattu { $changed } valokuva
   *[other] Korjattu { $changed } valokuvaa
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Korjattu { $changed } valokuva
   *[other] Korjattu { $changed } valokuvaa
}. { $outside ->
    [one] { $outside } korjaus
   *[other] { $outside } korjausta
} ei mahtunut
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Korjattu { $changed } valokuva
   *[other] Korjattu { $changed } valokuvaa
}. { $failed ->
    [one] { $failed } valokuva
   *[other] { $failed } valokuvaa
} epäonnistui
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Korjattu { $changed } valokuva
   *[other] Korjattu { $changed } valokuvaa
}. { $outside ->
    [one] { $outside } korjaus
   *[other] { $outside } korjausta
} ei mahtunut. { $failed ->
    [one] { $failed } valokuva
   *[other] { $failed } valokuvaa
} epäonnistui

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Sovitettu { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Zoomaa sisään (hiiren rulla)
develop-canvas-fit-hint = Sovita ikkunaan (kaksoisnapsauta valokuvaa)
develop-canvas-zoom-out-hint = Zoomaa ulos (hiiren rulla)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Valitse yksi kirjastossa

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Avataan…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Ennen
develop-focus-before-hint = Näytä valokuva ilman muokkauksia
develop-focus-compare-hint = Muokkaamaton vasemmalla, muokattu oikealla
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Näytä paneelit uudelleen
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Lopeta
develop-focus-exit-hint = { $hint } tai Esc

# The focus points.
develop-focus-points-name = Tarkennuspisteet
develop-focus-points-hint = Näytä, mihin kamera tarkensi
develop-focus-points-unavailable = Kamera ei tallentanut tarkennuspisteitä tähän valokuvaan

# The camera JPEG.
develop-camera-jpeg-name = Kameran JPEG
develop-camera-jpeg-hint = Näytä kameran tekemä JPEG ilman muokkauksiasi
develop-camera-jpeg-opening = Avataan JPEG-tiedostoa…
develop-error-camera-jpeg-cannot-show = JPEG-tiedostoa ei voi näyttää: { $technical-details }
develop-error-camera-jpeg-show = JPEG-tiedoston näyttäminen epäonnistui: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Vedä nähdäksesi toisen kohdan tai napsauta valokuvaa
develop-error-loupe-update = 100%-näkymän päivittäminen epäonnistui: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = Kirjastossa ei ole valokuvia
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } / { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, kopio { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, rajattu
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Kursori
    [repair] Korjaus
    [gray] Harmaa
    [brush] Sivellin
    [linear] Lineaarinen
    [radial] Säteittäinen
    [brightness] Kirkkaus
    [color] Väri
    [wheel] Väriympyrä
    [subject] Kohde
    [dodge] Vaalenna
    [sky] Taivas
   *[filmstrip] Filmirulla
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Valitse tasoja ja vedä maskin kahvoja
develop-tool-repair-help = Poista pölyä, ihovirheitä ja ohuita viivoja
develop-tool-grey-help = Napsauta jotakin, jonka pitäisi olla neutraalin harmaa, asettaaksesi valkotasapainon
develop-tool-dodge-help = Vaalenna ja tummenna: maalaa valokuvan osia vaaleammiksi tai tummemmiksi vähitellen
develop-tool-compare-hint = Jaettu näkymä: muokkaamaton vasemmalla, muokattu oikealla. Vedä jakajaa
develop-tool-filmstrip-hint = Näytä kirjaston valokuvat alla
develop-tool-export-hint = Lisää avoin valokuva vientijonoon
develop-tool-export-name = Vie…
develop-tool-mask-name = Maski
develop-tool-people-select-label = Valitse
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Maalaa alue, jota taso muuttaa ({ $shortcut }).
    Lisää valitun tason maskiin. Jos tausta on valittu, se luo tason ({ $command }+Z poistaa sen).
develop-tool-brush-help-no-shortcut = Maalaa alue, jota taso muuttaa.
    Lisää valitun tason maskiin. Jos tausta on valittu, se luo tason ({ $command }+Z poistaa sen).
develop-tool-linear-help = Vedä valokuvaan saadaksesi liukuman reunasta toiseen.
    Lisää valitun tason maskiin. Jos tausta on valittu, se luo tason ({ $command }+Z poistaa sen).
develop-tool-radial-help = Vedä valokuvaan saadaksesi pyöreän liukuman.
    Lisää valitun tason maskiin. Jos tausta on valittu, se luo tason ({ $command }+Z poistaa sen).
develop-tool-brightness-help = Napsauta valokuvaa valitaksesi kaiken, jolla on sama kirkkaus.
    Lisää valitun tason maskiin. Jos tausta on valittu, se luo tason ({ $command }+Z poistaa sen).
develop-tool-color-help = Napsauta valokuvaa valitaksesi kaiken, jolla on sama väri.
    Lisää valitun tason maskiin. Jos tausta on valittu, se luo tason ({ $command }+Z poistaa sen).
develop-tool-wheel-help = Valitse värialue väriympyrässä.
    Lisää valitun tason maskiin. Jos tausta on valittu, se luo tason ({ $command }+Z poistaa sen).
develop-tool-subject-help = Piirrä laatikko jonkin ympärille valitaksesi sen.
    Lisää valitun tason maskiin. Jos tausta on valittu, se luo tason ({ $command }+Z poistaa sen).
develop-tool-sky-help = Valitse taivas ilman sen heijastuksia.
    Lisää valitun tason maskiin. Jos tausta on valittu, se luo tason ({ $command }+Z poistaa sen).
develop-tool-people-help = Retusoi henkilöitä tai valitse heidän hiuksensa, ihonsa, silmänsä tai muita osia.
    Valinta lisää valitun tason maskiin. Jos tausta on valittu, se luo tason ({ $command }+Z poistaa sen).
develop-tool-mask-help = Väritä valitun tason maski punaiseksi ({ $shortcut }).
    Tasot, joissa ei ole muutoksia, näyttävät sen aina.
develop-tool-mask-help-no-shortcut = Väritä valitun tason maski punaiseksi.
    Tasot, joissa ei ole muutoksia, näyttävät sen aina.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Valitse valokuvia kirjastossa tai avaa yksi kehityksessä tulostaaksesi.
print-photos-not-loaded = Valittuja valokuvia ei voitu ladata.
print-photos-to-print = Tulostettavat valokuvat:
print-photo-number = Valokuva { $number }
print-save-as-pdf = Tallenna PDF-muodossa…
print-print = Tulosta
print-presets-title = Esiasetukset
print-my-presets = Omat esiasetukset
print-save-as-preset = Tallenna esiasetuksena…
print-save-as-preset-hint = Tallenna nykyiset asetukset myöhempää käyttöä varten
# { $name } is the raw preset name.
status-print-preset-deleted = Tulostusesiasetus "{ $name }" poistettu
error-print-presets-save = Esiasetusten tallennus epäonnistui: { $technical-details }
status-print-preset-saved = Tulostusesiasetus "{ $name }" tallennettu
print-preset-new-name = Uusi nimi: "{ $name }"
print-preset-name-label = Esiasetuksen nimi
print-preset-name-taken = Toisella esiasetuksella on jo tämä nimi
status-print-preset-renamed = Tulostusesiasetus nimetty uudelleen: "{ $name }"
print-printer = Tulostin
print-no-printers = Tulostimia ei löytynyt. Tallenna sen sijaan PDF-muodossa.
print-choose-printer = Valitse tulostin
print-printer-default = { $name } (oletus)
print-copies = Kopiot:
print-layout = Asettelu
print-template = Mallipohja
print-layout-template = { $template ->
    [single-image] Yksi kuva
    [contact-sheet] Kontaktiarkki
   *[picture-package] Kuvapaketti
}
print-rotate-to-fit = Kierrä sopivaksi
print-alignment = Kohdistus
print-alignment-value = { $alignment ->
   *[center] Keskitetty
    [top-left] Ylävasen
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Rivit: " }
print-columns-prefix = { "Sarakkeet: " }
print-spacing-prefix = { "Väli: " }
print-cells = Solut:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Lisää solu
print-page = Sivu
print-paper = Paperi
print-paper-custom = Mukautettu
print-orientation = Suunta
print-orientation-value = { $orientation ->
   *[portrait] Pysty
    [landscape] Vaaka
}
print-margins = Reunukset (mm):
print-margin-side = { $side ->
    [top] { "Y " }
    [right] { "O " }
    [bottom] { "A " }
   *[left] { "V " }
}
print-output = Tuloste
print-dpi-prefix = { "DPI: " }
print-sharpening = Terävöitys
print-sharpening-value = { $preset ->
    [none] Ei mitään
    [print-glossy] Kiiltävä tuloste
    [print-matte] Matta tuloste
   *[screen] Näyttö
}
print-sharpening-amount = Määrä
print-nothing-to-preview = Ei mitään esikatseltavaa.
print-page-of = Sivu { $current } / { $total }
print-guides = Apulinjat
print-choose-printer-first = Valitse ensin tulostin.
print-printer-gone = Tulostin ei ole enää käytettävissä. Valitse toinen.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Päivitä nykyisillä asetuksilla
print-preset-rename-menu = Nimeä uudelleen…
print-preset-changed-hint = Asetuksia on muutettu tallennuksen jälkeen. Napsauta käyttääksesi esiasetusta uudelleen.
print-preset-apply-hint = Napsauta ottaaksesi tämän esiasetuksen käyttöön

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (kopio alkuperäisestä)
export-format-unknown = Tuntematon
export-overwrite-policy = { $policy ->
   *[ask] Kysy
    [rename] Nimeä uudelleen
    [skip] Ohita
    [overwrite] Korvaa
}
export-status-wait-finished = Odota, kunnes nykyinen vienti on valmis, tai pysäytä se
export-status-dropped = { $count ->
    [one] { $count } aiempi valokuva vailla tiedostoa: ei enää jonossa
   *[other] { $count } aiempaa valokuvaa vailla tiedostoa: ei enää jonossa
}
export-status-preset-missing = Projektin vientiesiasetusta "{ $name }" ei enää ole
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , kopio { $copy }
} lisätty vientijonoon: { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}{ $project-kind ->
    [same] { "" }
    [folder] . Ensimmäisen valokuvan projekti määrää kansion ja vesileiman
   *[different] . Ensimmäisen valokuvan projekti määrää vesileiman
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , kopio { $copy }
} on jo vientijonossa
export-status-left-over = { $count ->
    [one] { $count } valokuva jäi edellisestä viennistä. Tyhjennä jono viedäksesi muita
   *[other] { $count } valokuvaa jäi edellisestä viennistä. Tyhjennä jono viedäksesi muita
}
export-queue-header = { $count ->
    [one] { $count } valokuva jonossa
   *[other] { $count } valokuvaa jonossa
}
export-queue-clear = Tyhjennä
export-queue-empty = Ei valokuvia jonossa. Valitse Vie… Kehityksessä tai Kirjastossa.
export-queue-remove-hint = Poista jonosta. Valokuva säilyy kirjastossa
export-queue-photo-label-copy = { $filename }, kopio { $number }
export-action-publish = Julkaise…
export-action-export-and-publish = Vie ja julkaise…
export-action-publish-hint = Kysyy ensin gallerian ja sen, mitä kävijät saavat tehdä
export-action-not-ready-hint = Lisää valokuvat jonoon ja valitse ensin tallennuspaikka
export-action-export = Vie
export-action-export-hint = Vie jonossa olevat valokuvat
export-camera-jpeg = Kameran JPEG RAW+JPEG-pareista
export-camera-jpeg-publish-hint = Julkaisee kameran tekemän JPEG-kuvan ilman muokkauksiasi
export-camera-jpeg-hint = Vie kameran tekemän JPEG-kuvan ilman muokkauksiasi, mutta kaikilla alla olevilla asetuksilla. Muut valokuvat viedään tavalliseen tapaan.
export-camera-jpeg-disabled-hint = Alkuperäisen kopiot ovat aina RAW-tiedostoja
export-watermark = Vesileima
export-file = Tiedosto
export-format = Muoto
export-quality = Laatu
export-lossless = Häviötön
export-lossless-hint = Säilyttää jokaisen pikselin ennallaan. Tiedostot ovat paljon suurempia
export-bit-depth = Bittisyvyys
export-bit-depth-value = { $depth ->
    [bits-8] 8 bittiä
   *[bits-16] 16 bittiä
}
export-hdr-color-space-hint = Väriavaruus: Rec. 2020, 10 bittiä
export-hdr-jpeg-hint = Tiedosto sisältää myös tavallisen valokuvan, joten se näyttää oikealta kaikkialla. HDR-ohjelmat ja -näytöt näyttävät kirkkaammat kohokohdat (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Tiedosto sisältää vain kirkkaamman valokuvan (HDR10). Ohjelmat ilman HDR:ää voivat näyttää sen liian tummana tai liian kirkkaana. JPEG-tiedostot näyttävät oikealta kaikkialla.
export-hdr = HDR: valkoista kirkkaammat kohokohdat
export-hdr-disabled-hint = Valitse ensin väriavaruus oman profiilisi sijaan
export-color-space = Väriavaruus
export-profile = Profiili…
export-profile-hint = Käytä ICC-tiedostoa RGB:lle tai CMYK:lle, esimerkiksi painotalosi profiilia.
export-intent = Tarkoitus
export-intent-hint = Mitä tapahtuu väreille, joita ei voi tulostaa. Perceptual tiivistää kaikki värit tehdäkseen niille tilaa, ja relative colorimetric vain leikkaa ne pois. Profiilit ilman taulukoita tekevät aina jälkimmäisen.
export-status-cmyk-profile = Tämä profiili on CMYK:lle. Se toimii JPEG- ja TIFF-tiedostojen kanssa
error-export-profile = Profiilia ei voi käyttää: { $technical-details }
export-size = Koko
export-resize = Muuta kokoa
export-enlarge-hint = Valittua kokoa pienemmät valokuvat saavat uusia yksityiskohtia tällä tietokoneella toimivalta neuroverkolta, enintään nelinkertaiseen leveyteen. Kestää sekunteja valokuvaa kohti näytönohjaimella ja minuutteja ilman.
export-enlarge-no-size = Valitse koko suurentaaksesi valokuvia
export-sharpen-for = Terävöitä varten
export-sharpen-preset = { $preset ->
    [off] Pois
    [screen] Näyttö
    [print-glossy] Kiiltävä tuloste
   *[print-matte] Matta tuloste
}
export-amount = Määrä
export-metadata = Metatiedot
export-metadata-copy-hint = Alkuperäisen kopio säilyttää kaikki metatietonsa, mukaan lukien mukautetut kentät ja sijainnin. Viennin metatietovalintoja ei käytetä.
error-export-metadata-fields = Mukautettujen metatietokenttien luettelointi epäonnistui: { $technical-details }
export-metadata-include = Sisällytä
export-metadata-choice = { $choice ->
   *[all] Kaikki
    [none] Ei mitään
    [custom] Mukautettu
}
export-metadata-camera = Kamera, valotus ja päivämäärä
export-metadata-location = Sijainti (GPS)
export-metadata-description = Otsikko ja kuvateksti
export-metadata-comments = Kommentit
export-metadata-copyright = Tekijänoikeudet ja tekijä
export-metadata-keywords = Avainsanat
export-metadata-rating = Arvostelu ja väritunniste
export-metadata-edits = Lumenarkin muokkaukset
export-metadata-edits-hint = Muut voivat nähdä, miten muokkasit valokuvaa
export-metadata-custom-fields = Mukautetut metatietokentät
export-metadata-no-custom-fields = Mukautettuja kenttiä ei vielä ole. Voit lisätä niitä Asetuksissa, sivulla Metatiedot.
export-metadata-select-all = Valitse kaikki
export-metadata-select-none = Poista valinnat
export-watermark-copy-hint = Alkuperäisen kopiossa ei ole vesileimaa.
export-watermark-project-hint = Näiden valokuvien projektilla on oma vesileima, jota käytetään sen sijaan.
export-save-to = Tallenna kohteeseen
export-destination = { $destination ->
    [folder] Yhteen kansioon
    [library-folders] Kansioihin kuten Kirjastossa
   *[originals] Alkuperäisten viereen
}
export-destination-library-folders-hint = Jokainen valokuva menee virtuaalista kansiotaan vastaavaan kansioon valitun kansion sisään. Useassa virtuaalikansiossa oleva valokuva viedään kerran.
export-destination-originals-hint = Jokainen valokuva menee alkuperäisensä kansioon. Siellä olevia tiedostoja ei koskaan korvata.
export-if-file-exists = Jos tiedosto on olemassa
export-folder = Kansio
export-choose-folder = Valitse…
export-no-folder-chosen = Ei valittua kansiota
export-only-for-project = Vain näille valokuville, koska niiden projektilla on oma kansio levyllä.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Täysi tarkkuus
    [long-edge] Pitkä sivu { $pixels } px
    [width] Leveys { $pixels } px
    [height] Korkeus { $pixels } px
   *[percent] { $percent }% koosta
}
export-own-size-long-edge = Pitkä sivu…
export-own-size-width = Leveys…
export-own-size-height = Korkeus…
export-own-size-percent = Prosentti…
export-resize-drag-hint-enlarged = Napsauta syöttääksesi luvun tai vedä. Pienemmät valokuvat suurennetaan tekoälyllä
export-resize-drag-hint-not-enlarged = Napsauta syöttääksesi luvun tai vedä. Pienempiä valokuvia ei suurenneta

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Odottaa
export-state-not-exported = Ei viety
export-state-stopped-hint = Vienti pysäytettiin
export-state-exporting = Viedään…
export-state-exported = Viety
export-state-skipped-hint = Tiedosto on olemassa: { $path }
export-state-skipped = Ohitettu
export-state-failed = Epäonnistui
export-status-exported-file = Viety: { $path }
export-status-skipped-file = Ei viety, tiedosto on olemassa: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Vienti pysäytetty
   *[finished] Vienti valmis
}: { $written } viety{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } ohitettu
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } epäonnistunut
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } ei viety
}
export-progress-photos = { $done } / { $total }
export-progress-enlarging = { $done } / { $total }, suurennetaan { $percent }%
error-export-failed = Vienti epäonnistui: { $technical-details }
error-export-folder-missing = Vienti epäonnistui: kansiota { $path } ei löytynyt. Kytke sen asema tai valitse toinen
export-status-exporting = { $count ->
    [one] Viedään { $count } valokuva…
   *[other] Viedään { $count } valokuvaa…
}
export-stopping = Pysäytetään…
export-stop = Pysäytä vienti
export-show = Näytä
export-continue = Jatka vientiä
export-continue-hint = Vie loput samoilla asetuksilla ja nimillä
export-left-to-export = { $count ->
    [one] { $count } valokuva jäljellä vietäväksi
   *[other] { $count } valokuvaa jäljellä vietäväksi
}
error-export-queue-save = Vientijonon tallennus epäonnistui: { $technical-details }
export-stopping-after-current = Pysäytetään nykyisen valokuvan jälkeen…
export-cancel-hint = Pysäytä nykyisen valokuvan jälkeen tai sen suurentamisen aikana. Jo viedyt tiedostot säilyvät
export-retry-failed = Yritä { $count } epäonnistunutta uudelleen
export-retry-remaining = Vie jäljellä olevat { $count }
export-retry-hint = Jättää valmiit valokuvat pois. Käyttää yllä olevia asetuksia

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = RAW+JPEG-parien JPEG
export-preset-summary-enlarges = Pienemmät valokuvat suurennetaan tekoälyllä
export-preset-summary-watermark = Vesileima: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Tallenna: yhteen kansioon
    [library-folders] Tallenna: kansioihin kuten Kirjastossa
   *[originals] Tallenna: alkuperäisten viereen
}
export-preset-summary-folder = Kansio: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Alkuperäinen
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Tulostus
    [print-jpeg] Tulostus (JPEG)
    [email] Sähköposti
   *[dng-archive] DNG (arkisto)
}
export-builtin-preset-description = { $preset ->
    [original] Täysi tarkkuus, minimaalinen pakkaus
    [instagram] 1080px JPEG, optimoitu sosiaaliseen mediaan
    [web] 2048px JPEG verkkogallerioita varten
    [web-webp] 2048px WebP moderneja selaimia varten
    [print] Täyden tarkkuuden 16-bittinen TIFF Adobe RGB:ssä
    [print-jpeg] Täyden tarkkuuden JPEG q95 Adobe RGB:ssä
    [email] 1024px JPEG jakamista varten
   *[dng-archive] Kopioi alkuperäinen RAW-tiedosto DNG:nä
}
export-presets-title = Esiasetukset
export-my-presets = Omat esiasetukset
export-no-presets = Ei vielä yhtään. Valitse oikealla olevat asetukset ja tallenna ne.
export-save-as-preset = Tallenna esiasetuksena…
export-save-as-preset-hint = Tallenna oikealla olevat asetukset myöhempää käyttöä varten
status-export-preset-deleted = Vientiesiasetus "{ $name }" poistettu
error-export-presets-save = Esiasetusten tallennus epäonnistui: { $technical-details }
status-export-preset-saved = Vientiesiasetus "{ $name }" tallennettu
export-preset-new-name = Uusi nimi: "{ $name }"
export-preset-name-label = Esiasetuksen nimi
export-preset-destination-hover = { $destination ->
    [folder] Yhteen kansioon
    [library-folders] Kansioihin kuten Kirjastossa
   *[originals] Alkuperäisten viereen
}: { $folder }
export-preset-include-destination = Sisällytä tallennuspaikka
export-preset-name-taken = Toisella esiasetuksella on jo tämä nimi
status-export-preset-renamed = Vientiesiasetus nimetty uudelleen: "{ $name }"
error-export-preset-rename = Esiasetuksen uudelleennimeäminen epäonnistui: { $technical-details }
export-preset-update = Päivitä nykyisillä asetuksilla
export-preset-rename-menu = Nimeä uudelleen…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Asetuksia on muutettu tallennuksen jälkeen. Napsauta käyttääksesi esiasetusta uudelleen.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] 7 päivän kuluttua
    [month] 30 päivän kuluttua
    [three-months] 90 päivän kuluttua
    [year] Vuoden kuluttua
   *[date] Tiettynä päivänä
}
gallery-visitors-may = Kävijät saavat
gallery-rights = { $rights ->
   *[view] katsella
    [comment] kommentoida
    [comment-and-rate] kommentoida ja arvostella
}
gallery-rights-view-hint = Näkee valokuvat. Kukaan ei voi muokata niitä.
gallery-rights-comment-hint = Näkee valokuvat ja voi kirjoittaa kommentteja. Kukaan ei voi muokata niitä.
gallery-rights-comment-and-rate-hint = Näkee valokuvat, voi kirjoittaa kommentteja sekä antaa tähtiä ja väritunnisteita. Kukaan ei voi muokata niitä.
gallery-bring-back = Tuo takaisin Lumenarkiin
gallery-bring-back-comments = Kommentit
gallery-bring-back-comments-disabled = Kävijät eivät saa kommentoida
gallery-bring-back-ratings = Tähdet ja värit
gallery-bring-back-ratings-disabled = Kävijät eivät saa arvostella
gallery-link-ends = Linkki päättyy
# The order of year, month, and day must stay.
gallery-date-hint = VVVV-KK-PP
gallery-date-invalid = Anna tuleva päivämäärä, esimerkiksi 2027-01-31
gallery-publish-heading = { $count ->
    [one] Julkaise { $count } valokuva
   *[other] Julkaise { $count } valokuvaa
}
gallery-watermark-value = “{ $text }”
gallery-watermark-none = Ei mitään. Kävijät voivat ladata kuvat ilman vesileimaa
gallery-publish = Julkaise
gallery-publish-disabled-hint = Anna ensin nimi ja linkin päättymispäivä
gallery-section = Galleria
gallery-new-gallery = Uusi galleria
gallery-name = Nimi
gallery-name-hint = Kävijät näkevät sen
gallery-send-with = Lähetä valokuvien mukana
gallery-send-with-hint = Kaikki muu jää tälle tietokoneelle. Tätä ei voi muuttaa myöhemmin.
gallery-metadata-title = Otsikko
gallery-metadata-caption = Kuvateksti
gallery-metadata-capture-time = Kuvausaika
gallery-metadata-camera = Kamera ja valotus
gallery-metadata-copyright = Tekijä ja tekijänoikeudet
gallery-metadata-copyright-hint = Kuvien sisällä. Galleria ei näytä sitä
gallery-metadata-location = Sijainti
gallery-metadata-location-hint = Kävijät näkevät, missä valokuvat on otettu
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Kävijät saavat: { $rights ->
    [view] katsella
    [comment] kommentoida
   *[comment-and-rate] kommentoida ja arvostella
}. Linkki päättyy { $end }.
gallery-existing-location-shown = Tämä galleria näyttää valokuviensa sijainnin.
gallery-existing-location-not-shown = Tämä galleria ei näytä valokuviensa sijaintia.
gallery-existing-photos-hint = Valokuvat, jotka ovat jo tässä galleriassa, saavat uuden kuvansa ja säilyttävät kommentit. Otsikot ja muut metatiedot pysyvät julkaisun mukaisina.
gallery-estimate-now = Voit jatkaa työskentelyä, kun valokuvia lähetetään.
gallery-estimate-minutes = { $minutes ->
    [one] Tämä kestää noin minuutin, jos Hubilla on tavallinen pyyntörajoitus. Voit jatkaa työskentelyä ja sulkea Lumenarkin. Se jatkuu seuraavalla käynnistyskerralla.
   *[other] Tämä kestää noin { $minutes } minuuttia, jos Hubilla on tavallinen pyyntörajoitus. Voit jatkaa työskentelyä ja sulkea Lumenarkin. Se jatkuu seuraavalla käynnistyskerralla.
}
gallery-export-to = Vie kohteeseen
gallery-export-to-choice = { $choice ->
   *[files] Tiedostot
    [gallery] Galleria
    [both] Molemmat
}
gallery-show-galleries = Näytä galleriat
gallery-pictures = Gallerian kuvat
gallery-colors-hint = Värit ovat sRGB:tä. Alkuperäisiä ei koskaan lähetetä galleriaan.
gallery-status-watermark-location = Vesileima on oikealla Vienti-moduulissa
error-gallery-edits-save = Valokuvia ei julkaistu, koska muokkauksia ei voi tallentaa: { $technical-details }
gallery-status-connect-hub = Yhdistä ensin Lumenark Hubiin
error-gallery-publish = Valokuvia ei julkaistu: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
} lisätty galleriaan “{ $name }”

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Julkaistaan, { $count } valokuva jäljellä
   *[other] Julkaistaan, { $count } valokuvaa jäljellä
}
gallery-state-not-finished = Ei valmis
gallery-state-ended = Linkki on päättynyt
gallery-state-link-ended-on = Linkki päättyi { $end }
gallery-state-link-works-until = Linkki toimii { $end } asti
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } valokuva
   *[other] { $photos } valokuvaa
} · Kävijät saavat: { $rights ->
    [view] katsella
    [comment] kommentoida
   *[comment-and-rate] kommentoida ja arvostella
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Yksi kommentti tai arvostelu
       *[other] { $feedback } kommenttia ja arvostelua
    }
}
gallery-copy-link = Kopioi linkki
gallery-open = Avaa
gallery-stop-publishing = Lopeta julkaisu
gallery-continue = Jatka
gallery-change-terms = Muuta…
gallery-change-terms-hint = Mitä kävijät saavat tehdä ja milloin linkki päättyy
gallery-change-terms-disabled-hint = Mahdollista, kun linkki on olemassa
gallery-end-link = Päätä linkki…
gallery-give-up = Luovuta…
gallery-hide-photos = Piilota valokuvat
gallery-photos = Valokuvat
gallery-retry-failed = Yritä { $count } epäonnistunutta uudelleen
gallery-retry-hint = Käyttää nykyisiä muokkauksia
gallery-take-out = Poista…
gallery-take-out-disabled-hint = Lopeta julkaisu ensin
gallery-status-ended = Galleria on lopetettu. Kävijät eivät voi enää avata sitä
error-gallery-store-change = Gallerian muutoksen tallennus epäonnistui: { $technical-details }
gallery-window-title = Galleriat
gallery-no-galleries = Ei vielä gallerioita.
gallery-no-galleries-hint = Valitse “Galleria” Vienti-moduulissa julkaistaksesi valokuvia.
gallery-on-server = Palvelimella { $server }
gallery-other-computers = Muilta tietokoneilta
gallery-other-computers-hint = Niiden nimet, linkit ja valokuvat tunnetaan vain siellä.
gallery-share-dates = Luotu { $created }, päättyy { $ends }
gallery-question-end-title = Lopetetaanko “{ $name }”?
gallery-question-end-body = Kävijät eivät voi enää avata galleriaa. Tätä ei voi peruuttaa, mutta voit julkaista valokuvat uudelleen uudella linkillä.
gallery-question-end-accept = Lopeta
gallery-question-end-share-title = Lopetetaanko tämä linkki?
gallery-question-end-share-body = Kävijät eivät voi enää avata galleriaa. Tätä ei voi peruuttaa.
gallery-question-end-share-accept = Päätä linkki
gallery-question-take-out-title = Poistetaanko tämä valokuva galleriasta?
gallery-question-take-out-body = Kävijät eivät enää näe sitä. Valokuva säilyy kirjastossasi.
gallery-question-take-out-accept = Poista
gallery-change-title = Muuta galleriaa

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = “{ $name }” on julkaistu
publishing-notice-not-finished = “{ $name }” ei ole valmis
error-galleries-read = Gallerioiden lukeminen epäonnistui: { $technical-details }
error-gallery-read = Gallerian lukeminen epäonnistui: { $technical-details }
error-publishing-failed = Julkaiseminen epäonnistui: { $technical-details }
error-publishing-stop = Julkaisemisen pysäyttäminen epäonnistui: { $technical-details }
error-publishing-pause-backup = Varmuuskopion gallerioiden keskeyttäminen epäonnistui: { $technical-details }
publishing-stop-hint = Voit jatkaa myöhemmin valikon kohdassa ”Galleriat”
publishing-progress = { $done } / { $total }
publishing-continues-in = Jatkuu { $seconds } s kuluttua
publishing-publishing = Julkaistaan
publishing-hide-message = Piilota tämä ilmoitus

# Shared shell controls and Settings child pages in this increment.
action-reset = Palauta
action-export = Vie…
action-import = Tuo…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Kumoa muutokset kohdassa { $name }
settings-name-label = Nimi

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Teema
theme-save-as = Tallenna nimellä…
theme-save-as-hint = Tallenna nykyinen ulkoasu nimellä
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Palaa teemaan ”{ $name }”
theme-update = Päivitä
# { $name } is the raw built-in or user theme name.
theme-update-hint = Tallenna nykyinen ulkoasu teemaan ”{ $name }”
theme-rename = Nimeä uudelleen…
theme-delete-hint = Nykyinen ulkoasu säilyy
theme-export-hint = Tallenna nykyinen ulkoasu tiedostoksi toista tietokonetta varten
theme-import-hint = Lisää teema tiedostosta ja ota se käyttöön
theme-name-hint = Nimi
theme-save-anyway = Tallenna silti
theme-name-disabled-hint = Valitse nimi, jota millään muulla teemalla ei ole
theme-faint-warning = ⚠ Osa teksteistä on liian haaleaa helppolukuiseksi. Katso alla oleva luettelo.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Teema ”{ $name }” tallennettu
# { $name } is the raw new theme name.
status-theme-renamed = Teeman uusi nimi on ”{ $name }”
# { $name } is the raw deleted theme name.
status-theme-deleted = Teema ”{ $name }” poistettu
error-themes-save = Teemojen tallentaminen epäonnistui: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Viety kohteeseen { $path }
error-theme-export = Teeman vieminen epäonnistui: { $technical-details }
error-theme-import = Teeman tuominen epäonnistui: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Teema ”{ $name }” tuotu
theme-file-filter = Teemat
theme-accent-color = Korostusväri
theme-choose-color-hint = Valitse mikä tahansa väri
theme-other-color = Muu
theme-around-photo = Valokuvan ympärillä
theme-around-photo-hint = Vain harmaana, koska sävy muuttaisi sitä, miten näet värit
theme-spacing = Välistys
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Tilava
   *[compact] Kompakti
}
theme-text-size = Tekstin koko
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Tai paina { $key } ja +, − tai 0
theme-legibility = Luettavuus
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } : 1
theme-contrast-good = Hyvä
theme-contrast-too-faint = ⚠ Liian haalea
theme-contrast-minimum = Kontrastin tulisi olla vähintään 4,5:1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Oranssi
    [yellow] Keltainen
    [green] Vihreä
    [teal] Turkoosi
    [blue] Sininen
    [violet] Violetti
   *[pink] Pinkki
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Musta
    [near-black] Lähes musta
    [dark-gray] Tummanharmaa
    [middle-gray] Keskiharmaa
    [light-gray] Vaaleanharmaa
   *[white] Valkoinen
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Teksti paneeleissa
    [secondary-text-on-panels] Toissijainen teksti paneeleissa
    [accent-on-panels] Korostusväri paneeleissa
   *[text-on-accent] Teksti korostusvärin päällä
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Kenttiä tiedoille, joilla ei ole muuta paikkaa, kuten asiakas tai työnumero. Täytä ne valokuvien viereen Kirjastossa. Ne kuuluvat myös XMP-aputiedostoihin ja vientiin, jossa on kaikki metatiedot.
custom-fields-library-unavailable = Kirjasto ei ole käytettävissä.
custom-field-new-name-hint = Uuden kentän nimi
custom-field-delete-hint = Poista tämä kenttä
custom-field-delete-disabled-hint = Valokuvat tai mallit käyttävät tätä kenttää tai ovat käyttäneet sitä aiemmin. Voit vain nimetä sen uudelleen.
custom-field-not-used = Ei käytössä
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Ei käytössä, lähteestä { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } valokuva
   *[other] { $count } valokuvaa
}, lähteestä { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Mukautettua kenttää ei löytynyt luettelosta: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Mukautettu kenttä on yhä käytössä arvoissa tai malleissa: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Mukautettua metatietomallia ei löytynyt luettelosta: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Mukautetun metatiedon nimi { $name } on jo käytössä täällä
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Virheelliset mukautetut metatiedot: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Tekstejä, jotka ovat usein samat, kuten tietyn asiakkaan tekstit. Käytä mallia valokuvien viereen Kirjastossa tai valokuvia tuodessasi. Se ei koskaan korvaa arvoa.
custom-templates-add-field-first = Lisää ensin mukautettu kenttä.
custom-template-name-hint = Asiakas X
custom-template-value-hint = Ei täytetty
custom-template-save = Tallenna malli
custom-template-save-disabled-hint = Anna nimi ja teksti vähintään yhdelle kentälle
custom-template-edit = Muokkaa…
custom-template-edit-hint = Muuta tätä mallia. Valokuvat säilyttävät arvonsa
custom-template-delete-hint = Poista tämä malli. Valokuvat säilyttävät arvonsa
custom-template-new = Uusi malli…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Näyttönimi, jolla uudet kommentit allekirjoitetaan. Sen muuttaminen ei muuta olemassa olevia kommentteja. Nimi on paikallinen tälle käyttäjälle ja tietokoneelle; asetusprofiilit ja viedyt profiilitiedostot eivät sisällä sitä. Jos yhdistät Lumenark Hubin, muut näkevät tämän nimen siellä.
collaboration-name-title = Nimi uusille kommenteille
collaboration-save-name = Tallenna nimi
collaboration-reset-os-name = Palauta käyttöjärjestelmän nimi
collaboration-reset-os-name-hint = Käytä taas tämän tietokoneen käyttäjätilin nimeä
status-collaboration-name-os = Nimi on taas käyttöjärjestelmän käyttäjätilin nimi
status-collaboration-name-saved = Yhteistyönimi on tallennettu
collaboration-name-error-empty = Virheellinen kommentti: kommentin kirjoittaja ei voi olla tyhjä
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Virheellinen kommentti: kommentin kirjoittaja ei voi ylittää { $max } merkkiä
collaboration-name-error-control = Virheellinen kommentti: kommentin kirjoittaja sisältää tukemattoman ohjausmerkin

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Kumoa
    [redo] Tee uudelleen
    [copy-adjustments] Kopioi säädöt
    [paste-adjustments] Liitä säädöt
    [new-layer] Uusi taso
    [group-layers] Ryhmitä tasot
    [ungroup-layers] Pura tasoryhmä
    [duplicate-layer] Monista taso
    [toggle-layer] Näytä tai piilota taso
    [brush-size-down] Pienennä sivellintä
    [brush-size-up] Suurenna sivellintä
    [previous-photo] Edellinen valokuva
    [next-photo] Seuraava valokuva
    [show-before] Näytä ennen
    [toggle-compare] Vertaa ennen ja jälkeen
    [toggle-filmstrip] Filmirulla
    [toggle-mask-overlay] Maskin peittokuva
    [toggle-focus-points] Tarkennuspisteet
    [show-camera-jpeg] Kameran JPEG
    [toggle-focus-mode] Tarkennustila
    [toggle-second-window] Toinen ikkuna
    [tool-cursor] Kohdistintyökalu
    [tool-crop] Rajaustyökalu
    [tool-brush] Sivellintyökalu
    [tool-dodge-burn] Vaalenna ja tummenna
    [tool-repair] Korjaustyökalu
    [tool-grey] Valitse neutraali harmaa
    [show-grid] Ruudukko
    [show-loupe] Suurennuslasi
    [compare-photos] Vertaa kahta valokuvaa
    [select-all] Valitse kaikki valokuvat
    [open-photo] Avaa valokuva
    [rating-0] Arvostelu: ei tähtiä
    [rating-1] Arvostelu: 1 tähti
    [rating-2] Arvostelu: 2 tähteä
    [rating-3] Arvostelu: 3 tähteä
    [rating-4] Arvostelu: 4 tähteä
    [rating-5] Arvostelu: 5 tähteä
    [flag-pick] Lippu: poimi
    [flag-reject] Lippu: hylkää
    [flag-none] Lippu: ei mitään
    [label-red] Väritunniste: punainen
    [label-orange] Väritunniste: oranssi
    [label-yellow] Väritunniste: keltainen
    [label-green] Väritunniste: vihreä
    [label-blue] Väritunniste: sininen
    [label-purple] Väritunniste: violetti
    [label-magenta] Väritunniste: magenta
    [capture] Ota valokuva kameralla
    [delete] Poista (taso, korjaus tai valokuva)
    [cancel] Peruuta tai sulje
    [import] Tuo valokuvia
    [export] Vie valokuvia
   *[settings] Asetukset
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Yleiset
    [library] Kirjasto
    [rating-flags-labels] Arvostelu, liput ja väritunnisteet
    [edit] Muokkaus
    [tools] Työkalut
    [layers] Tasot
   *[view] Näkymä
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] Kirjastossa
    [develop] Kehityksessä
   *[everywhere] { "" }
}
shortcut-search = Hae
shortcut-reset-all = Palauta kaikki
shortcut-export-hint = Tallenna pikanäppäimet tiedostoksi toista tietokonetta varten
shortcut-same-key-hint = Sama näppäin voi tehdä eri asioita Kirjastossa ja Kehityksessä.
shortcut-nothing-found = Mitään ei löytynyt
shortcut-press-key = Paina näppäintä…
shortcut-no-key = Ei näppäintä
shortcut-no-binding = Ei mitään
shortcut-choose-key-hint = Napsauta valitaksesi toisen näppäimen
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Käytössä myös kohteelle { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } on jo käytössä kohteelle { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Silloin kohteelle { $names } ei ole näppäintä
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Käytä kohteelle ”{ $action }”
shortcut-choose-another-key = Valitse toinen näppäin
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }” ja “{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }” ja { $rest }
shortcut-file-filter = Pikanäppäimet
# { $path } is the raw export destination.
status-shortcuts-exported = Viety kohteeseen { $path }
error-shortcuts-export = Pikanäppäinten vieminen epäonnistui: { $technical-details }
status-shortcuts-imported = Pikanäppäimet tuotu
error-shortcuts-import = Pikanäppäinten tuominen epäonnistui: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Automaattinen
settings-screen-colors-hint = Värit, jotka näyttösi voi näyttää
settings-screen-colors-profile-button = Profiili…
settings-screen-colors-profile-hint = Käytä kalibroidun näytön profiilia (ICC-tiedosto)
settings-screen-colors-each-screen = Jokaisella näytöllä on oma valintansa. Siirrä Lumenarkin ikkuna ensin toiselle näytölle.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS muuntaa värit jokaiselle näytöllesi, joten valittavaa ei ole. Se saa ne Display P3 -muodossa, jossa on enemmän värejä kuin sRGB:ssä.
    [from-srgb-macos] macOS muuntaa värit jokaiselle näytöllesi, joten valittavaa ei ole.
    [from-srgb] HDR tai automaattinen värinhallinta on päällä tällä näytöllä, joten Windows muuntaa värit. Oma valintasi otetaan taas käyttöön, kun molemmat ovat pois päältä.
    [own-choice] Tämä on oma valintasi, riippumatta siitä, mitä järjestelmään on asetettu.
    [probably-from-srgb] Työpöytäsi muuntaa näytön värit ja odottaa sRGB:tä. Valitse jotain muuta vain, jos tiedät, ettei omasi tee niin.
    [no-profile] Järjestelmään ei ole asetettu väriprofiilia tälle näytölle, joten käytetään sRGB:tä.
    [unusable] Järjestelmään asetettua väriprofiilia ei voi käyttää, joten käytetään sRGB:tä.
   *[system-profile] Käytetään järjestelmään tälle näytölle asetettua väriprofiilia.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Näytä valkoista kirkkaammat kohokohdat
screens-hdr-problem = { $kind ->
    [no-brighter] Tämä näyttö ei näytä mitään valkoista kirkkaampaa.
    [off-windows] Tällä näytöllä ei ole HDR:ää, tai se on pois päältä Windowsin asetuksissa kohdassa Järjestelmä > Näyttö.
    [needs-wayland] Linuxissä tämä vaatii Waylandia käyttävän työpöydän, esimerkiksi GNOME 48:n tai KDE Plasma 6.3:n tai uudemman.
    [desktop-unsupported] Työpöytäsi ei tue tätä. Se vaatii GNOME 48:n tai KDE Plasma 6.3:n tai uudemman.
    [driver-too-old] HDR on pois päältä tällä näytöllä, tai näytönohjaimen ohjain on liian vanha. Vaaditaan Mesa 25.1 tai uudempi tai uusi NVIDIA-ohjain.
   *[off-system] HDR on pois päältä järjestelmän asetuksissa kohdassa Näytöt, tai näytöllä ei ole HDR:ää.
}
screens-hdr-peak-label = Näytön kirkkaimmat kohokohdat
screens-hdr-peak-unknown = Tuntematon
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Työpöytäsi ei kerro tätä. Se on näytön teknisissä tiedoissa, esimerkiksi 600 mallissa DisplayHDR 600.
screens-hdr-headroom-note = Kohokohdat ovat enintään { $headroom } kertaa valkoista kirkkaampia. Näyttövedoksissa, pienoiskuvissa ja tavallisille näytöille tarkoitetuissa tiedostoissa ei ole kirkkaampia kohokohtia.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Näytön väriprofiilia ei voi käyttää: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Mihin työpöytä sen sijoittaa
screens-second-screen-missing = { $screen }, ei yhdistetty
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Ikkuna täyttää tämän näytön avautuessaan
status-second-screen-disconnected = Toisen ikkunan näyttö irrotettiin

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Näytä valokuva ikkunassa toista näyttöä varten
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Toinen ikkuna – Lumenark
error-second-window-update = Toisen ikkunan päivittäminen epäonnistui: { $technical-details }
screens-second-window-full-screen-hint = Ilman kehystä
screens-second-window-full-screen = Koko näyttö
screens-second-window-leave-full-screen = Poistu koko näytöstä

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Ei mitään
    [size] Koko
    [strength] Voimakkuus
   *[both] Koko ja voimakkuus
}
pen-pressure-use-hint = Mitä kynän kovempi painaminen muuttaa. Valmiit vedot pysyvät ennallaan.
pen-settings-brush-title = Sivellin
pen-settings-pressure-changes = Paine muuttaa
pen-settings-feel = Tuntuma
pen-settings-feel-soft = Pehmeä
pen-settings-feel-firm = Jäykkä
pen-settings-feel-hint = Kuinka kovasti sinun on painettava. Kaksoisnapsauta saadaksesi keskikohdan.
pen-settings-smallest-size = Pienin koko
pen-settings-smallest-size-hint = Siveltimen koko hyvin kevyellä paineella
pen-settings-smallest-size-disabled = Paine ei muuta kokoa
pen-settings-smallest-strength = Pienin voimakkuus
pen-settings-smallest-strength-hint = Siveltimen voimakkuus hyvin kevyellä paineella
pen-settings-smallest-strength-disabled = Paine ei muuta voimakkuutta
pen-settings-smooth-strokes = Tasaiset vedot
pen-settings-smooth-strokes-hint = Tasoittaa tärisevää kättä. Viiva seuraa kynää viiveellä.
pen-settings-try-title = Kokeile kynää
pen-settings-second-window-title = Toinen ikkuna
pen-settings-touch-title = Kosketus
pen-settings-fingers-move = Sormet siirtävät ja zoomaavat valokuvaa
pen-settings-fingers-move-hint = Muussa tapauksessa ne maalaavat. Kämmen ohitetaan, kun kynää käytetään.
pen-settings-found-tablets-title = Löydetyt tabletit
pen-settings-tablet-keys-title = Tabletin näppäimet ja rulla

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Tabletteja ei löytynyt. Kynät toimivat Windowsissa kuten hiiri; paine vaatii "Windows Ink" -toiminnon tabletin ohjaimessa.
    [macos] Tabletteja ei löytynyt. macOS:ssä Lumenark ei vielä voi lukea kyniä; ne toimivat kuten hiiri.
   *[other] Tabletteja ei löytynyt. Waylandissa työpöydän on tuettava tablettiprotokollaa. X11:ssä kynät toimivat kuten hiiri. Jos työpöytä ei näytä tablettia asetuksissaan, ohjain voi esittää kynän hiirenä.
}
pen-device-capabilities = { $capabilities ->
    [none] ei ilmoitettuja ominaisuuksia
    [pressure] paine
    [tilt] kallistus
    [eraser] pyyhekumi
    [pressure-tilt] paine, kallistus
    [pressure-eraser] paine, pyyhekumi
    [tilt-eraser] kallistus, pyyhekumi
   *[pressure-tilt-eraser] paine, kallistus, pyyhekumi
}
pen-now-label = Kynä nyt:
pen-now-away = poissa
pen-now-tip = kärki
pen-now-eraser = pyyhekumi
pen-button-name = { $button ->
    [tip] Kärki
    [lower] Alempi painike
   *[upper] Ylempi painike
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Piirrä tähän. Valokuva ei muutu.
pen-trial-clear = Tyhjennä
pen-trial-pressure = Paine { $percent } %
pen-trial-no-pressure = Painetta ei löytynyt
pen-no-pressure-help = { $platform ->
    [windows] Tämä oli hiiri tai kynä ilman painetta. Ota kynää varten käyttöön "Windows Ink" tabletin ohjaimen asetuksissa.
    [macos] macOS:ssä Lumenark ei vielä voi lukea kynien painetta.
   *[other] Tämä oli hiiri tai kynä ilman painetta. Lumenark lukee paineen Waylandissa, ei vielä X11:ssä. Jos työpöytä ei näytä tablettia asetuksissaan, ohjain voi esittää kynän hiirenä.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Kun kynää käytetään siellä
    [always] Aina
   *[never] Ei koskaan
}
pen-tablet-move-photo-hint = Siirrä valokuvaa
pen-tablet-brush-hint = Maalaa tason maski
pen-tablet-erase-hint = Pyyhi maskista
pen-tablet-slider-size = Koko
pen-tablet-slider-strength = Voimakkuus
pen-tablet-mask-hint = Väritä valitun tason maski punaiseksi

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Näyttää saman valokuvan tabletille, jossa on näyttö, tai mille tahansa muulle näytölle. Työpöydän on laajennettava päänäyttöä, ei peilikuvata sitä.
pen-second-window-screen = Näyttö
pen-second-window-tools = Työkalut
pen-second-window-tools-hint = Sivellin, pyyhekumi ja korjaus toisessa ikkunassa
pen-second-window-side-label = Työkalujen puoli
pen-second-window-side-left = Vasen
pen-second-window-side-right = Oikea
pen-second-window-open-with-app = Avaa se sovelluksella, jos näyttö on yhdistetty
pen-second-window-open-with-app-disabled = Valitse ensin näyttö
pen-second-window-show-pen = Näytä kynä myös pääikkunassa
pen-second-window-main-follows = Pääikkuna näyttää saman kohdan valokuvasta
pen-second-window-main-follows-hint = Zoomaus ja siirtäminen toisessa ikkunassa tekee saman pääikkunassa
pen-second-window-close = Sulje toinen ikkuna
pen-second-window-open = Avaa toinen ikkuna

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Ei mitään
    [brush-size] Siveltimen koko
    [brush-strength] Siveltimen voimakkuus
    [zoom] Zoomaus
    [photos] Seuraava ja edellinen valokuva
   *[history] Tee uudelleen ja kumoa
}
pen-no-keys-help = { $platform ->
    [linux] Työpöytä ei ilmoita näppäimiä eikä rullaa. Se tekee niin Waylandissa tableteille, jotka se tuntee, kunhan niillä ei ole muuta käyttöä sen asetuksissa. Jos ohjain lähettää niille pikanäppäimiä, valitse ne ohjaimessa sekä katso tai muuta niitä täällä:
   *[other] Tässä järjestelmässä tabletin ohjain lähettää pikanäppäimiä sen näppäimille ja rullalle. Valitse ne ohjaimessa sekä katso tai muuta niitä täällä:
}
pen-tablet-keys-shortcuts-button = Pikanäppäimet…
pen-tablet-keys-hint = Paina näppäintä tai käännä rullaa löytääksesi sen täältä. Sillä välin ne eivät tee muuta.
pen-tablet-fallback-name = Tabletti
pen-dial-kind-name = { $kind ->
    [dial] Rulla
    [ring] Rengas
   *[strip] Nauha
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Rulla { $number }
    [ring] Rengas { $number }
   *[strip] Nauha { $number }
}
pen-key-name = Näppäin { $number }
pen-key-action-nothing = Ei mitään

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Kohinanpoisto
    [sharpen] Terävöitys
    [super-resolution] Superresoluutio
    [subject-masking] Kohteen maskaus
    [sky-masking] Taivaan maskaus
    [background-masking] Taustan maskaus
    [auto-tagging] Automaattiset avainsanat
    [culling-assist] Karsinta-avustaja
    [content-aware-remove] Sisältötietoinen poisto
    [natural-language-edit] Luonnollisen kielen muokkaus
   *[other] { $capability }
}
ai-feature-suggest-keywords = Ehdota avainsanoja
ai-provider-choice = { $provider ->
    [ollama-local] Ollaman kanssa
    [mistral-cloud] Mistral AI:n kanssa ☁
    [claude-cloud] Anthropic Clauden kanssa ☁
    [openai-compatible] Toisen palvelimen kanssa (OpenAI-yhteensopiva) ☁
   *[other] { $provider }
}
ai-provider-off = Pois
ai-settings-empty-hint = Ehdotetut avainsanat lisätään Kirjastossa “Ehdota avainsanoja” -toiminnolla.
ai-introduction-ollama = Ollama on ilmainen sovellus, joka ajaa tekoälymalleja tietokoneellasi. Asenna se osoitteesta ollama.com ja sen jälkeen malli, joka näkee valokuvia, esimerkiksi llava.
ai-introduction-mistral = Tarvitset tilin Mistral AI:hin, joka on ranskalainen yritys, ja API-avaimen osoitteesta console.mistral.ai. Mistral AI voi veloittaa sinua jokaisesta valokuvasta.
ai-introduction-anthropic = Tarvitset tilin Anthropiciin, joka on yhdysvaltalainen yritys, ja API-avaimen osoitteesta platform.claude.com. Anthropic veloittaa sinua jokaisesta valokuvasta. Malli claude-haiku-5-5 maksaa paljon vähemmän kuin oletus.
ai-introduction-openai-compatible = OpenAI ja monet muut palveluntarjoajat sekä omalle tietokoneellesi asennettavat ohjelmat, kuten LM Studio. Useimmat palveluntarjoajat tarvitsevat API-avaimen ja veloittavat sinua jokaisesta valokuvasta.
ai-settings-address = Osoite
ai-settings-model = Malli
ai-settings-endpoint-hint = Esim. https://api.openai.com/v1
ai-settings-model-hint = Malli, joka näkee valokuvia
ai-permission-local = Valokuvat pysyvät tällä tietokoneella.
ai-permission-remote = ☁ Valokuvat lähetetään palvelimelle { $server }
ai-permission-explanation = Vain kun pyydät avainsanoja tai avustajan, jonka sallit alla. Ne ovat pienennettyjä kopioita ilman sijaintia ja muita metatietoja. Palveluntarjoaja päättää, kuinka kauan se säilyttää ne.
ai-permission-allow = Salli valokuvien lähettäminen sinne
ai-permission-assistants = Avustajat voivat myös lähettää valokuvia sinne
ai-permission-assistants-hint = Avustajille, jotka olet yhdistänyt Avustajat-osiossa. Ne valitsevat valokuvat, ja palveluntarjoaja voi veloittaa sinua jokaisesta
ai-api-key-label = API-avain
ai-api-key-temporary = ✔ Säilytetään, kunnes suljet Lumenarkin
ai-api-key-keychain = ✔ Tämän tietokoneen avainnipussa
ai-api-key-remove = Poista avain
ai-api-key-save = Tallenna avain
ai-check-connection = Tarkista yhteys
ai-check-no-photo-hint = Ei lähetä valokuvaa
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Valmis käyttämään mallia { $model }
    [reachable-unknown] { $provider } on tavoitettavissa, mutta ei kerro, onko sillä mallia { $model }
    [model-missing] Palvelussa { $provider } ei ole mallia { $model }
    [model-cannot-see] Malli { $model } ei näe valokuvia
    [ollama-status] Ollama palautti tilan { $status }
    [ollama-missing] Ollamassa ei ole mallia { $model }. Asenna se komennolla: ollama pull { $model }{"\u000A"}Asennetut mallit: { $installed-kind ->
        [none] ei yhtään
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Valitse ensin asetuksissa, miten avainsanoja ehdotetaan
ai-allow-photos-first = Salli ensin asetuksissa valokuvien lähettäminen palveluntarjoajalle
ai-no-catalog-open = Ei avattua luetteloa
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Avainsanoja ei voi ehdottaa: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = API-avainta ei voitu poistaa avainnipusta: { $kind ->
    [missing] API-avain ei ole tällä tietokoneella. Syötä se uudelleen asetuksissa
    [locked] Tämän tietokoneen avainnippu on lukittu tai ei käytettävissä
    [not-working] Tämän tietokoneen avainnippu ei toimi
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Syötä ensin osoite
ai-config-invalid-address = Tämä ei ole osoite
ai-config-invalid-endpoint = { $endpoint } ei ole osoite
ai-config-enter-model = Syötä sellaisen mallin nimi, joka näkee valokuvia
ai-config-invalid-model = Tämä ei ole mallin nimi
ai-config-enter-api-key = Syötä ensin API-avaimesi
ai-config-insecure-api-key-address = Osoitteen on alettava merkeillä https://, koska muuten muut voivat lukea API-avaimen
ai-config-invalid-api-key-characters = API-avain sisältää virheellisiä merkkejä
ai-config-provider-not-set-up = Palvelua { $provider } ei ole määritetty
ai-keychain-missing = API-avain ei ole tällä tietokoneella. Syötä se uudelleen asetuksissa
ai-keychain-locked = Tämän tietokoneen avainnippu on lukittu tai ei käytettävissä
ai-keychain-not-working = Tämän tietokoneen avainnippu ei toimi
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Valokuvaa ei ole
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } ei vastannut ajoissa
    [unreachable] { $server } ei ole tavoitettavissa. Tarkista osoite ja internet-yhteys
    [too-much-data] { $server } lähetti liikaa dataa
    [no-usable-answer] { $provider } ei lähettänyt käyttökelpoista vastausta
    [declined] { $provider } hylkäsi tämän valokuvan
    [key-required] { $provider } tarvitsee API-avaimen. Syötä se asetuksissa
    [key-rejected] { $provider } ei hyväksy API-avainta. Tarkista se asetuksissa
    [no-credit] Tililläsi palvelussa { $provider } ei ole saldoa{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } ei salli tätä API-avaimellasi{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] Palvelussa { $provider } ei ole mallia { $model }, tai osoite on virheellinen{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } sai liikaa pyyntöjä, tai saldosi on käytetty loppuun{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } on siirtynyt. Syötä sen uusi osoite asetuksissa
    [server-problem] Palvelussa { $provider } on tällä hetkellä ongelma ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } hylkäsi valokuvan ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Ollamaan ei saada yhteyttä osoitteessa { $endpoint }. Asenna se osoitteesta ollama.com ja käynnistä se
    [ollama-health-invalid-response] Virheellinen vastaus Ollamalta: { $technical-details }
    [ollama-generate-unreachable] Ollaman tavoittaminen osoitteessa { $endpoint } epäonnistui: { $technical-details }. Onko `ollama serve` käynnissä?
    [ollama-model-missing] Ollama-virhe { $status }: { $technical-details }
    [ollama-provider-status] Ollama-virhe { $status }: { $technical-details }
    [ollama-invalid-json] Virheellinen JSON Ollamalta: { $technical-details }
   *[raw] { $technical-details }
}
# Raw-only compatibility messages keep the previous inline English byte-identical.
# Their argument is explicitly technical details and is never claimed as translated.
ai-problem-raw = { $technical-details }
ai-error-not-configured = { $technical-details }
ai-error-provider = { $technical-details }
ai-error-unusable = { $technical-details }
ai-error-health-check = { $technical-details }
# Structured app-owned errors use stable capability display keys, not routing keys.
ai-error-unsupported-capability = Palvelu '{ $provider }' ei tue ominaisuutta: { $capability ->
    [denoise] Kohinanpoisto
    [sharpen] Terävöitys
    [super-resolution] Superresoluutio
    [subject-masking] Kohdemaski
    [sky-masking] Taivasmaski
    [background-masking] Taustamaski
    [auto-tagging] Automaattiset avainsanat
    [culling-assist] Valinta-avustaja
    [content-aware-remove] Sisällönmukainen poisto
    [natural-language-edit] Luonnollisen kielen muokkaus
   *[other] { $capability }
}
ai-error-no-keywords = Vastauksessa ei ole avainsanoja
ai-error-cancelled = toiminto peruutettu
ai-error-no-provider = Palvelua ei ole valittu ominaisuudelle: { $capability ->
    [denoise] Kohinanpoisto
    [sharpen] Terävöitys
    [super-resolution] Superresoluutio
    [subject-masking] Kohdemaski
    [sky-masking] Taivasmaski
    [background-masking] Taustamaski
    [auto-tagging] Automaattiset avainsanat
    [culling-assist] Valinta-avustaja
    [content-aware-remove] Sisällönmukainen poisto
    [natural-language-edit] Luonnollisen kielen muokkaus
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Odota muita valokuvia tai lopeta avainsanojen etsiminen
ai-keyword-start = Haetaan avainsanoja { $count ->
    [one] { $count } valokuvaan
   *[other] { $count } valokuvaan
} palvelun { $provider } avulla…
ai-tag-summary = { $tagged-kind ->
    [zero] Avainsanoja ei lisätty
   *[nonzero] Lisättiin avainsanat { $tagged ->
        [one] { $tagged } valokuvaan
       *[other] { $tagged } valokuvaan
    }
}{ $stopped-kind ->
    [stopped] , ja pysähtyi ennen kuin kaikki { $total } olivat valmiit
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } valokuvan
       *[other] { $failed } valokuvan
    } kohdalla epäonnistui: { $problem }
}
ai-keyword-progress-hint = Haetaan avainsanoja palvelun { $provider } avulla
ai-keyword-progress-count = { $done } / { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Valokuvat lähetetään palvelimelle { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Avustajien tekemät muutokset
assistant-log-description = Mitä avustajat ovat tehneet tässä kirjastossa, uusin ensin. Valokuvan muokkaukset voi kumota Kehitys-osiossa.
assistant-log-read-error = Muutosten lukeminen epäonnistui: { $technical-details }
assistant-log-empty = Avustajat eivät ole vielä muuttaneet mitään
assistant-log-only-last = Vain viimeiset { $count } näytetään.
assistant-log-title = { $tool ->
    [rating] Arvostelu
    [color-label] Väritunniste
    [flag] Lippu
    [keywords] Avainsanat
    [new-folder] Uusi kansio
    [custom-fields] Mukautetut kentät
    [preset] Esiasetus
    [new-layer] Uusi taso
    [layer] Taso
    [import-started] Tuonti aloitettu
    [import-stopped] Tuonti pysäytetty
    [import-ended] Tuonti lopetettu
    [asked-for-keywords] Pyysi avainsanoja
    [ai-keywords] AI-avainsanat
    [ai-denoise] AI-kohinanpoisto
    [server-settings] Palvelimen asetukset
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Arvostelu: { $value }
    [color-label] Väritunniste: { $value }
    [flag] Lippu: { $value }
    [keywords] Avainsanat: { $value }
    [new-folder] Uusi kansio: { $value }
    [preset] Esiasetus: { $value }
    [new-layer] Uusi taso: { $value }
    [layer] Taso: { $value }
    [import-started] Tuonti aloitettu: { $value }
    [import-ended] Tuonti lopetettu: { $value }
    [asked-for-keywords] Pyysi avainsanoja: { $value }
    [ai-keywords] AI-avainsanat: { $value }
    [ai-denoise] AI-kohinanpoisto: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Ei vielä valmis
    [partial] Vain osa toimi
    [error] Epäonnistui
    [rejected] Estetty, mitään ei muuttunut
    [unknown] Keskeytyi, jotain saattoi muuttua
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } valokuva tai enemmän
   *[other] { $count } valokuvaa tai enemmän
}
assistant-log-show = Näytä
assistant-log-show-hint = Valitse nämä valokuvat Kirjastossa
assistant-log-disabled-import = Viimeistele tuonti tai vertailu ensin
assistant-log-disabled-missing = Kirjastossa ei ole enää näitä valokuvia
assistant-log-no-photos = Ei valokuvia
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Palvelin, jota sinä tai tuttavasi ylläpidätte, gallerioita ja jaettuja projekteja varten. Lumenark toimii täysin myös ilman sitä.
hub-settings-toggle = Käytä Lumenark Hubia
hub-status-waiting = Odotetaan Hubia…
hub-field-server = Palvelin
hub-field-port = Portti
hub-address-https-hint = Lumenark yhdistää HTTPS:llä. Jätä portti tyhjäksi, jos et tiedä sitä.
hub-button-connect = Yhdistä
hub-setup-found = ✔ Hub { $version } löytyi. Miten haluat yhdistää tämän tietokoneen?
hub-setup-kind-first = Hub on uusi
hub-setup-kind-add = Minulla on toinen tietokone
hub-setup-kind-join = Minut on kutsuttu
hub-setup-kind-recover = Olen kadottanut tietokoneeni
hub-setup-desc-first = Tästä tulee Hubin ensimmäinen tietokone. Saat palautuskoodin, joka on säilytettävä turvallisessa paikassa.
hub-setup-desc-add = Avaa tämä sivu tietokoneella, joka on jo yhdistetty, valitse “Lisää tietokone” ja syötä koodi tähän. Tämä tietokone saa sitten kaikki oikeutesi.
hub-setup-desc-join = Syötä koodi, jonka joku antoi sinulle projektiinsa. Koodit toimivat kerran ja 15 minuutin ajan.
hub-setup-desc-recover = Syötä palautuskoodisi. Kaikki muut tietokoneesi menettävät pääsyn. Koodi toimii vain kerran, ja saat uuden.
hub-field-recovery-code = Palautuskoodi
hub-field-code = Koodi
hub-field-computer-name = Tämän tietokoneen nimi
hub-field-your-name = Nimesi
hub-field-your-name-hint = Muut näkevät sen
hub-button-set-up = Määritä Hub
hub-button-connect-computer = Yhdistä tämä tietokone
hub-button-join-project = Liity projektiin
hub-button-recover = Palauta pääsy
hub-connected-server = Palvelin: { $server }
hub-button-change-server = Vaihda…
hub-status-connected = ✔ Yhdistetty, versio { $version }
hub-guest-description = Tämä Hub kuuluu toiselle. Voit osallistua heidän projekteihinsa, mutta et jakaa omiasi tai julkaista gallerioita.
hub-computers-guest = Tietokoneesi, joilla on pääsy:
hub-computers-owner = Tietokoneet, joilla on pääsy:
hub-computer-since = alkaen { $date }
hub-computer-this = Tämä tietokone
hub-warning-lost-code = Sinulla ei ole toimivaa palautuskoodia, koska Hubin vastaus sen kanssa katosi. Luo uusi, jotta et menetä pääsyäsi.
hub-button-add-computer = Lisää tietokone
hub-button-add-computer-hint = Toista henkilöä varten jaa projekti ja kutsu hänet sinne
hub-button-new-recovery-code = Uusi palautuskoodi…
hub-button-new-recovery-code-hint = Jos et löydä omaasi tai joku muu on nähnyt sen
hub-button-disconnect = Irrota tämä tietokone
hub-button-disconnect-local = Irrota ilmoittamatta Hubille
hub-button-disconnect-local-hint = Poistaa avaimen tältä tietokoneelta. Hub listaa tietokoneen edelleen, kunnes poistat sen toisella
hub-pairing-code-label = Syötä tämä koodi toisella tietokoneella:
hub-pairing-code-expiry = Se toimii kerran ja vielä { $minutes } minuuttia.
hub-pairing-code-warning = Vain omille tietokoneillesi: koodin haltija saa kaikki oikeutesi.
hub-question-remove-title = Poistetaanko “{ $name }”?
hub-question-remove-text = Se menettää pääsyn Hubiin välittömästi. Sen valokuvat ja muokkaukset jäävät siihen.
hub-question-disconnect-title = Irrotetaanko tämä tietokone?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Tämä tietokone menettää pääsyn Hubiin. Valokuvasi ja muokkauksesi jäävät tänne.{ $only-kind ->
    [only] { " " }Se on ainoa tietokone, jolla on pääsy, joten voit palata vain palautuskoodilla.
   *[other] { "" }
}
hub-question-change-server-title = Vaihdetaanko palvelin?
hub-question-change-server-text = Toinen palvelin tarvitsee oman määrityksen, ja jaettujen projektien synkronointi lakkaa. Tämä tietokone säilyttää pääsyn nykyiseen. Jos et halua sitä, irrota se ensin.
hub-question-new-recovery-code-title = Luodaanko uusi palautuskoodi?
hub-question-new-recovery-code-text = Nykyinen lakkaa toimimasta välittömästi. Kaikki tietokoneet säilyttävät pääsynsä.
hub-button-disconnect-confirm = Irrota
hub-button-create-confirm = Luo
hub-recovery-code-title = Tallenna palautuskoodisi
hub-recovery-code-description = Jos kadotat joskus kaikki tietokoneesi, tämä koodi on ainoa tie takaisin Hubiisi. Aiemmat eivät enää toimi. Sitä ei näytetä uudelleen, eikä Lumenark tallenna sitä.
hub-recovery-code-saved-toggle = Tallensin koodin turvalliseen paikkaan
hub-button-done = Valmis
hub-status-disconnected = Tämä tietokone on irrotettu Hubista
hub-status-disconnected-removal = Irrotettu. Poista tämä tietokone luettelosta myös toisella
hub-status-connected-success = Tämä tietokone on yhdistetty Hubiin
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Se on saattanut silti onnistua, joten yritä uudelleen
hub-problem-name-not-saved = Hub ei saanut nimeäsi. Tallenna se uudelleen. { $problem }
hub-problem-key-refused-access-lost = Hub ei enää hyväksy tämän tietokoneen avainta. Yhdistä se uudelleen. Valokuvasi ja muokkauksesi ovat yhä täällä

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Syötä palvelimen osoite
    [invalid] “{ $server }” ei ole palvelimen osoite
    [has-credentials] Osoite ei saa sisältää käyttäjänimeä tai salasanaa
    [has-extra] Syötä vain palvelin, kuten { $host }, ilman sen jälkeistä osaa
    [needs-https] Lumenark yhdistää vain HTTPS:llä, koska muuten muut verkossa voivat lukea avaimen. Hub tarvitsee varmenteen
    [invalid-port] Portin on oltava välillä 1–65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } katkaisi yhteyden
    [certificate] Tämä tietokone ei luota palvelimen { $server } varmenteeseen. Asenna varmenne käyttöjärjestelmään tai tarkista osoite
    [timeout] { $server } ei vastannut ajoissa
    [unreachable] { $server } ei ole tavoitettavissa. Tarkista osoite ja yhteys
   *[raw] { $technical-details }
}
hub-error-not-a-hub = Osoitteessa { $server } ei ole Lumenark Hubia. Tarkista osoite ja portti
hub-error-hub-is-newer = Tämä Hub on liian uusi tälle Lumenark-versiolle. Päivitä Lumenark (Hub { $version })
hub-error-hub-is-older = Tämä Hub on liian vanha tälle Lumenark-versiolle. Päivitä Hub (Hub { $version })
hub-error-key-refused = Hub ei enää hyväksy tämän tietokoneen avainta. Yhdistä se uudelleen
hub-error-already-set-up = Tämä Hub on jo määritetty. Lisää tämä tietokone koodilla yhdistetystä tietokoneesta
hub-error-invalid-code = Koodi on virheellinen, käytetty tai vanhentunut. Pyydä uusi
hub-error-not-allowed = Sinulla ei ole oikeutta tehdä tätä. Kysy Hubin omistajalta
hub-error-needs-https = Hub ei hyväksy yhteyksiä ilman HTTPS:ää
hub-error-busy = Hub sai liikaa pyyntöjä. Yritä uudelleen { $seconds } sekunnin kuluttua
hub-error-not-found = Hubilla ei ole tätä enää
hub-error-access-ended = Sinulla ei ole enää pääsyä tähän projektiin
hub-error-not-ready = Tiedosto ei ole vielä Hubissa
hub-error-too-large = Hub ei hyväksy tämän kokoisia tiedostoja
hub-error-refused = Hub ei voinut tehdä tätä: { $technical-details }
hub-error-hub = Hubilla on ongelma: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Laajennukset lisäävät tehosteita, joita käytät tasoina. Ne eivät voi lukea tiedostojasi tai käyttää verkkoa.
plugin-install = Asenna…
plugin-install-hint = Valitse .wasm-tiedosto
plugin-none-installed = Yhtään laajennusta ei ole asennettu.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Laajennus “{ $name }” asennettu
plugin-status-updated = Laajennus “{ $name }” päivitetty
plugin-effect-menu = Tehoste
plugin-effect-menu-empty = Tehosteet tulevat laajennuksista
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Tämä tehoste ei toimi: { $technical-details }. Valokuva näytetään ilman sitä. Jos haluat viedä valokuvan, piilota tämä taso.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Tehosteen vaihtaminen epäonnistui: { $technical-details }
plugin-enabled-hint = Voiko laajennusta käyttää
plugin-remove-confirmation = Valokuvat, joissa on tämä tehoste, näytetään sitten ilman sitä. Ne voi viedä vain, jos taso on piilotettu.
plugin-remove-confirm = Poista laajennus
# kind is a stable presence key. Each branch is a complete list; Rust never
# joins translated fragments. author, license, and id remain raw plugin values.
plugin-details = { $kind ->
    [author-license-id] { $author } · { $license } · { $id }
    [author-license] { $author } · { $license }
    [author-id] { $author } · { $id }
    [author] { $author }
    [license-id] { $license } · { $id }
    [license] { $license }
    [id] { $id }
   *[none] { $id }
}
plugin-file-filter = Laajennukset
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = Laajennusta ei voi käyttää: tämä ei ole Lumenark-laajennus
plugin-error-manifest = Laajennusta ei voi käyttää: laajennuksen kuvaus on virheellinen: { $technical-details }
plugin-error-too-new = Laajennusta ei voi käyttää: laajennus tarvitsee uudemman Lumenark-version
plugin-error-access = Laajennusta ei voi käyttää: laajennus haluaa pääsyn johonkin, mitä Lumenark ei salli: { $technical-details }
plugin-error-incomplete = Laajennusta ei voi käyttää: laajennus on puutteellinen: { $technical-details }
plugin-error-damaged = Laajennusta ei voi käyttää: laajennus on vioittunut: { $technical-details }
plugin-error-too-slow = Laajennusta ei voi käyttää: laajennus kesti liian kauan
plugin-error-stopped = Laajennusta ei voi käyttää: laajennus pysähtyi virheeseen: { $technical-details }
