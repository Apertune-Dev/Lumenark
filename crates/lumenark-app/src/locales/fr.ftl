# lumenark: tag = fr
# lumenark: autonym = Français
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (développement)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark a dû se fermer : { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Prêt
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Utilisation du rendu CPU plus lent ({ $technical-details })
status-without-effect = L'effet « { $name } » ne peut pas être utilisé : { $technical-details }
error-folder-open = Impossible d'ouvrir le dossier : { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Version { $version }
settings-label = Paramètres
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Paramètres…
menu-plugins = Plugins…
menu-galleries = Galeries…
menu-shared-projects = Projets partagés…
menu-import-history = Historique d'importation…
menu-assistant-changes = Modifications par les assistants…
menu-catalog-backup = Sauvegarde du catalogue…
menu-about = À propos…
menu-exit = Quitter
menu-tooltip = Menu
module-library = Bibliothèque
module-develop = Développement
module-export = Exportation
module-print = Impression
module-export-hint-library = Sélectionnez d'abord les photos à exporter
module-export-hint-photo = Ouvrez d'abord une photo
about-title = À propos de Lumenark
about-credits = Crédits
about-license = Licence :
about-home-page = Page d'accueil
device-lost-saved = La carte graphique a cessé de répondre et Lumenark doit se fermer. Vos modifications sont enregistrées. Veuillez redémarrer Lumenark.
device-lost-unsaved = La carte graphique a cessé de répondre et Lumenark doit se fermer. Vos dernières modifications n'ont pas pu être enregistrées. Veuillez redémarrer Lumenark.
exit-save-error = Vos dernières modifications n'ont pas pu être enregistrées : { $technical-details }
status-photo-count = { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
status-video-opened = La vidéo est ouverte dans le lecteur par défaut
error-video-play = Impossible de lire la vidéo : { $technical-details }
error-thumbnail-create = Impossible de créer la miniature : { $technical-details }
error-catalog-read = Impossible de lire le catalogue : { $technical-details }
status-other-edits = { $author } a également modifié cette photo. Ces modifications sont dans l'historique
status-other-edits-assistant = Un assistant a également modifié cette photo. Ces modifications sont dans l'historique
status-edits-saved-again = Les modifications sont à nouveau enregistrées
error-edits-save-retry = Impossible d'enregistrer les modifications, nouvelle tentative : { $technical-details }
status-shared-photo-read-only = Vous ne pouvez pas modifier cette photo d'un projet partagé. Créez une copie virtuelle pour la modifier
error-edits-read = Impossible de lire les modifications : { $technical-details }
error-soft-proof = L'épreuve écran est désactivée : { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Vérification de la bibliothèque…
recovery-repairing = Réparation de la bibliothèque. Cela peut prendre quelques minutes…
recovery-replacing = Ouverture de la bibliothèque…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Détails : Ce fichier est le catalogue lui-même. Choisissez une sauvegarde
    [backup-missing] Détails : La sauvegarde a disparu : { $path }
    [damaged-copy] Détails : La copie diffère du fichier original
    [catalog-unsupported-version] Détails : La version du schéma du catalogue { $found } est plus récente que la version prise en charge { $supported }
    [catalog-not-found] Détails : Catalogue introuvable au chemin : { $path }
    [catalog-in-use] Détails : Le catalogue est en cours d'utilisation
    [catalog-damaged] Détails : Le catalogue est endommagé : { $technical-details }
   *[raw] Détails : { $technical-details }
}
recovery-damaged-title = Votre bibliothèque est endommagée
recovery-damaged-text = Une partie du fichier contenant votre bibliothèque et vos modifications ne peut pas être lue. Vos photos ne sont pas affectées. Lumenark peut essayer de la réparer et conserve le fichier endommagé.
recovery-damaged-open = Vous pouvez continuer sans la réparer, mais des photos peuvent manquer, les dommages peuvent s'aggraver et ce que vous modifiez maintenant peut être perdu.
recovery-wait = Pour la réparer, attendez que les importations, exportations et autres tâches soient terminées.
recovery-repair = Essayer de réparer
recovery-show-backups = Afficher les sauvegardes…
recovery-not-now = Pas maintenant
recovery-close = Fermer Lumenark
recovery-try-again = Réessayer
recovery-incomplete-title = La bibliothèque ne peut être que partiellement réparée
recovery-saved-photos = { $count ->
    [one] { $count } photo peut être récupérée.
   *[other] { $count } photos peuvent être récupérées.
}
recovery-lost-photos = { $count ->
    [one] Au moins { $count } photo est perdue de la bibliothèque. Son fichier n'est pas affecté et vous pouvez l'importer à nouveau.
   *[other] Au moins { $count } photos sont perdues de la bibliothèque. Leurs fichiers ne sont pas affectés et vous pouvez les importer à nouveau.
}
recovery-lost-edits = { $count ->
    [one] { $count } photo revient à des modifications antérieures, ou n'en a aucune.
   *[other] { $count } photos reviennent à des modifications antérieures, ou n'en ont aucune.
}
recovery-lost-others = { $count ->
    [one] Au moins { $count } autre entrée est perdue, comme une étape de l'historique, un dossier ou un mot-clé.
   *[other] Au moins { $count } autres entrées sont perdues, comme des étapes de l'historique, des dossiers ou des mots-clés.
}
recovery-left-projects = Les projets partagés sont déconnectés afin que rien ne soit supprimé pour les autres. Vous pouvez les rejoindre à nouveau.
recovery-lost-files = Fichiers des photos perdues
recovery-copy-files = Copier la liste
recovery-backup = La dernière bonne sauvegarde date du { $time }, avec { $count ->
    [one] { $count } photo.
   *[other] { $count } photos.
}
recovery-no-backup = Il n'y a pas de bonne sauvegarde dans le dossier de sauvegarde.
recovery-kept = Le fichier endommagé est conservé, quel que soit votre choix.
recovery-use-repaired = Utiliser la bibliothèque réparée
recovery-restore = Restaurer cette sauvegarde
recovery-failed-title = La bibliothèque ne peut pas être réparée
recovery-empty = Commencer avec une bibliothèque vide…
recovery-empty-title = Commencer avec une bibliothèque vide ?
recovery-empty-text = Les photos restent où elles sont et vous pouvez les importer à nouveau. La nouvelle bibliothèque n'a pas vos modifications, évaluations, dossiers et mots-clés. Le fichier endommagé est conservé.
recovery-empty-accept = Commencer à vide
recovery-status-repaired = La bibliothèque est réparée et aucune perte n'a été trouvée. Elle contient { $count ->
    [one] { $count } photo.
   *[other] { $count } photos.
} Le fichier endommagé est conservé sous { $path }
recovery-status-replaced = La bibliothèque est prête. Le fichier endommagé est conservé sous { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Paramètres
settings-page-general = Général
settings-page-appearance = Apparence
settings-page-import = Importation
settings-page-metadata = Métadonnées
settings-page-collaboration = Collaboration
settings-page-color = Écran et impression
settings-page-pen = Stylet et tablette
settings-page-export = Exportation
settings-page-codecs = Codecs
settings-page-backup = Sauvegarde
settings-page-ai = IA
settings-page-plugins = Plugins
settings-page-shortcuts = Raccourcis
settings-metadata-creator = Créateur et copyright
settings-metadata-custom-fields = Champs personnalisés
settings-metadata-custom-templates = Modèles pour champs personnalisés
settings-metadata-sidecars = Fichiers annexes XMP
settings-color-screen = Couleurs de l'écran
settings-color-hdr = Plage dynamique élevée
settings-color-soft-proof = Épreuve écran
settings-export-defaults-hint = Ce sont les mêmes choix que dans Exportation. Ils sont utilisés pour chaque photo exportée sans préréglage.
language-title = Langue
language-system-default = Langue du système
catalog-label-source = { $autonym } · Source
catalog-label-ai-draft = { $autonym } · Brouillon IA
catalog-label-ai-assisted-reviewed = { $autonym } · Assisté par IA · vérifié
catalog-label-unreviewed = { $autonym } · Non vérifié
catalog-label-reviewed = { $autonym } · Vérifié
language-catalog-not-loaded = Le catalogue « { $requested } » n'a pas pu être chargé.
language-explicit-fallback = « { $requested } » n'est pas disponible ; utilisation de { $active-name } ({ $active-tag }).
language-explicit-matched = « { $requested } » est remplacé par { $active-name } ({ $active-tag }).
language-system-fallback = Aucune langue du système ne correspond à un catalogue installé ; utilisation de { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Ouvrir le dossier des langues
language-open-folder-hint = Placez les fichiers de langue (.ftl) dans ce dossier pour ajouter ou corriger une langue, puis choisissez à nouveau la langue
language-progress = { $translated } textes sur { $total } sont traduits. L'anglais est utilisé pour les autres.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = « { $file } » ne peut pas être utilisé : { $technical-details }
language-file-says-english = « { $file } » indique toujours qu'il s'agit de l'anglais. Modifiez les lignes en haut qui commencent par « # lumenark: »
language-file-right-to-left = « { $file } » ne peut pas être utilisé : Lumenark ne peut pas encore afficher de texte de droite à gauche
language-file-outdated = { $count ->
    [one] « { $file } » contient 1 texte qui ne correspond pas à cette version de Lumenark. L'anglais est utilisé pour celui-ci.
   *[other] « { $file } » contient { $count } textes qui ne correspondent pas à cette version de Lumenark. L'anglais est utilisé pour ceux-ci.
}
language-system-effective = Langue effective : { $active-name } ({ $active-tag }).
settings-profiles-title = Profil de paramètres
settings-profiles-description = Différents ensembles de paramètres, par exemple pour la maison et pour un studio.
settings-start-with = Démarrer avec
settings-show-filmstrip = Afficher le bandeau de pellicule sous la photo
settings-read-ahead = Lire à l'avance la photo suivante et précédente
settings-read-ahead-hint = Elles s'ouvrent plus rapidement, mais nécessitent jusqu'à 1 Go de mémoire
settings-histogram = Histogramme
histogram-brightness = Lumière
settings-show-photo-map = Afficher une carte pour les photos avec un emplacement
settings-map-privacy = La carte provient d'OpenStreetMap, qui peut voir quelle zone vous consultez. Sans la carte, Lumenark ne la contacte pas et affiche toujours les coordonnées et le lieu.
settings-restore-panel-layout = Restaurer la disposition des panneaux
settings-restore-panel-layout-hint = Remettre les panneaux à côté de la photo à leur place initiale
status-panels-restored = Les panneaux sont revenus à leur place initiale
settings-interface-title = Interface
settings-reset-interface = Réinitialiser l'interface…
settings-reset-interface-hint = Revenir à l'apparence de Lumenark lors de son premier démarrage
settings-reset-confirmation = Cela réinitialise le thème, la taille du texte, les panneaux et leurs tailles, le bandeau de pellicule, l'histogramme, la taille des miniatures, ce avec quoi Lumenark démarre et la langue sur Langue du système. Les modifications du thème non enregistrées sont perdues.
settings-reset-preserved = Les photos, modifications, thèmes enregistrés, profils de paramètres, raccourcis et tous les autres paramètres sont conservés.
settings-reset-confirm = Réinitialiser
dialog-cancel = Annuler
status-interface-reset = L'interface est revenue à son apparence initiale
settings-import-description = Ce qui est suggéré lors de l'importation de photos. Vous pouvez le modifier à chaque fois.
settings-import-photos = Importer des photos
settings-new-raw = Nouvelles photos RAW
settings-sharpen-new-raw = Commencer avec l'accentuation et la réduction du bruit
settings-sharpen-new-raw-hint = Les appareils photo font de même pour leurs photos JPEG. La réduction du bruit dépend de la valeur ISO. Les photos déjà présentes dans la bibliothèque ne changent pas.
settings-correct-lens-new-raw = Commencer avec un objectif corrigé
settings-correct-lens-new-raw-hint = Utilise la base de données d'objectifs ou ce que l'appareil photo a stocké dans la photo. Les photos déjà présentes dans la bibliothèque ne changent pas.
settings-watched-folder = Dossier surveillé
settings-files = Fichiers
settings-tethered-sessions = Sessions tethered

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Enregistrer comme profil…
profile-none = Aucun
profile-selected-changed = { $name } (modifié)
profile-no-profiles = Pas encore de profils
profile-save-as = Enregistrer sous…
profile-save-as-hint = Enregistrer tous les paramètres et la disposition des panneaux sous un nom
profile-import = Importer…
profile-import-hint = Ajouter un profil à partir d'un fichier et l'utiliser
profile-undo-switch = Annuler le changement
profile-undo-switch-hint = Récupérer les paramètres que vous aviez avant
profile-always-start = Toujours démarrer avec ce profil
profile-always-start-hint = Les modifications des paramètres ne sont alors conservées que si vous mettez à jour le profil
profile-name-hint = Nom
profile-rename = Renommer
profile-rename-menu = Renommer…
profile-replace = Remplacer
profile-save = Enregistrer
status-profile-previous-restored = Les paramètres précédents sont rétablis
status-profile-renamed = Profil renommé en « { $name } »
status-profile-deleted = Profil « { $name } » supprimé
status-profile-start-with = Lumenark démarre avec le profil « { $name } »
status-profile-start-last = Lumenark démarre avec les derniers paramètres
error-profile-use = Impossible d'utiliser le profil : { $technical-details }
profile-rejected-settings = Cette version de Lumenark ne peut pas utiliser : { $names }
error-profile-save = Impossible d'enregistrer le profil : { $technical-details }
status-profile-applied = Paramètres de « { $name } » utilisés
status-profile-saved = Profil « { $name } » enregistré
error-profiles-save = Impossible d'enregistrer les profils : { $technical-details }
status-profile-exported = Exporté vers { $path }
error-profile-export = Impossible d'exporter le profil : { $technical-details }
error-profile-import = Impossible d'importer le profil : { $technical-details }
status-profile-imported = Profil « { $name } » importé
profile-import-missing-header = Absent de cet ordinateur, votre propre paramètre est donc conservé :
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Profil de couleur de l'écran : { $path }
    [soft-proof-profile] Profil pour l'épreuve écran : { $path }
    [export-color-profile] Profil de couleur pour les exportations : { $path }
    [export-folder] Dossier pour les exportations : { $path }
    [import-folder] Dossier pour les importations : { $path }
    [watched-folder] Dossier surveillé : { $path }
    [watched-destination] Dossier pour les photos du dossier surveillé : { $path }
    [tether-folder] Dossier pour le tethering : { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Mettre à jour
profile-update-hint = Enregistrer les paramètres actuels dans « { $name } »
profile-update-disabled-hint = Les paramètres sont les mêmes que dans le profil
profile-more = Plus
profile-export-menu = Exporter…
profile-export-hint = L'enregistrer comme fichier pour un autre ordinateur. Il contient vos textes de créateur et de copyright ainsi que les noms des dossiers, mais pas les paramètres de sauvegarde
profile-delete = Supprimer
profile-delete-hint = Les paramètres actuels restent tels quels
profile-file-filter = Profils de paramètres

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Compensation du point noir
settings-black-point-compensation-hint = Éclaircit légèrement les ombres, car aucune impression n'est aussi sombre qu'un écran. Sans cela, les détails dans les ombres très sombres sont perdus. Les tables perceptuelles des profils plus récents (version 4) le font toujours.
settings-soft-proof-enabled = Afficher la photo telle qu'elle apparaîtra imprimée
settings-soft-proof-no-profile = Profil : Aucun profil
settings-soft-proof-profile = Profil : { $file-name }
settings-soft-proof-profile-hint = Le profil ICC de l'imprimante et du papier, pour RVB ou CMJN
file-filter-color-profiles = Profils de couleur
settings-soft-proof-intent = Intention
rendering-intent = { $intent ->
   *[perceptual] Perceptuelle
    [relative-colorimetric] Colorimétrique relative
}
settings-gamut-warning = Avertissement de gamut
settings-gamut-warning-hint = Surligner les couleurs que l'imprimante ne peut pas reproduire.
settings-watermark-enabled = Filigrane à l'exportation
settings-watermark-enabled-hint = Appliqué à chaque exportation. Un filigrane de projet remplace celui-ci.
settings-watermark-text = Texte
settings-watermark-position = Position
settings-watermark-size = Taille
settings-watermark-size-value = { $scale } de la largeur
settings-watermark-opacity = Opacité
settings-watermark-color = Couleur
watermark-position = { $position ->
   *[top-center] Haut centre
    [top-left] Haut gauche
    [top-right] Haut droite
    [center-left] Centre gauche
    [center] Centre
    [center-right] Centre droite
    [bottom-left] Bas gauche
    [bottom-center] Bas centre
    [bottom-right] Bas droite
}
watermark-color = { $color ->
   *[white] Blanc
    [black] Noir
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Un assistant a modifié la bibliothèque
status-assistant-changed = { $count ->
    [one] Un assistant a modifié une photo
   *[other] Un assistant a modifié { $count } photos
}
status-assistant-edited-photo = { $author } a modifié cette photo. Vous pouvez l'annuler
status-assistant-edited-photo-default = Un assistant a modifié cette photo. Vous pouvez l'annuler
error-assistant-read-edits = Impossible de lire les modifications effectuées ailleurs : { $technical-details }
error-edited-elsewhere = La photo a été modifiée ailleurs en même temps
settings-assistants-title = Assistants
settings-assistants-description = Les assistants avec MCP, comme Claude, peuvent importer des photos, rechercher dans votre bibliothèque et évaluer et modifier des photos. Cela fonctionne également lorsque Lumenark est ouvert.
settings-assistants-allow-changes = Autoriser les modifications
settings-assistants-allow-changes-hint = Les assistants ne peuvent jamais supprimer de photos ni modifier les fichiers originaux
settings-assistants-install-instructions = Ajoutez ceci aux paramètres MCP de votre assistant et redémarrez-le :
action-copy = Copier
status-assistant-settings-copied = Paramètres copiés pour votre assistant
settings-assistants-privacy = Les assistants peuvent envoyer ce qu'ils voient à leur fournisseur, y compris des aperçus de photos.
settings-assistants-show-changes-hint = Ce que les assistants ont fait dans cette bibliothèque
settings-assistants-show-changes = Afficher les modifications…
status-compare-on = Comparaison avant/après activée — faites glisser le séparateur
status-compare-off = Comparaison avant/après désactivée

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Photos
error-open-photo = Impossible d'ouvrir la photo : { $technical-details }
status-opening-photo = Ouverture de { $path }…
status-needs-original = Cela nécessite l'original, qui se trouve sur un autre ordinateur et n'est pas encore ici
error-open-image = Impossible d'ouvrir l'image : { $technical-details }
status-photo-loaded = Chargé : { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Chargé : { $filename } ({ $width }x{ $height }). Modifications étrangères trouvées : { $fields }. Les champs globaux pris en charge sont importés lorsqu'ils sont compatibles
opening-report-title = { $report-kind ->
   *[develop] Compatibilité Développement pour { $filename }
    [combined] Rapports d'importation pour { $filename }
    [comments] Problèmes d'importation de commentaires pour { $filename }
}
status-project-preset-applied = Préréglage de projet « { $preset-name } » appliqué
error-open-compare-photo = Impossible d'ouvrir la photo de comparaison : { $technical-details }
dialog-edits-save-confirm = Vos dernières modifications n'ont pas pu être enregistrées : { $technical-details }{ "\u000A\u000A" }Continuer et les perdre ?
error-file-missing = Le fichier est manquant ou son lecteur n'est pas connecté : { $path }
error-photo-missing = La photo est manquante ou son lecteur n'est pas connecté
error-file-changed = Le fichier a été modifié par un autre programme après son importation : { $path }
error-project-folder-not-found = Le dossier sur disque du projet « { $project } » est introuvable : { $path }. Connectez son lecteur ou choisissez un autre dossier dans les paramètres du projet
error-image-not-in-catalog = La photo n'est pas dans le catalogue : { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = La sauvegarde a disparu : { $path }
error-restore-from-itself = Ce fichier est le catalogue lui-même. Choisissez une sauvegarde
error-damaged-copy = La copie diffère du fichier original
error-would-overwrite-original = Refus d'écraser une image originale : { $path }
error-destination-exists = Le fichier de destination existe déjà : { $path }
error-destination-required = Les photos sur un appareil photo ou une carte mémoire doivent être copiées vers un dossier
error-folder-missing = Ce dossier n'existe pas : { $path }
error-source-missing = Le dossier source est manquant ou son lecteur n'est pas connecté : { $path }
error-destination-missing = Le dossier de destination est manquant ou son lecteur n'est pas connecté : { $path }
error-copy-changed = La bibliothèque contient cette photo, mais son fichier est manquant ou a été modifié : { $path }
error-camera-locked = L'appareil photo n'affiche aucune photo. Déverrouillez-le et autorisez l'accès aux fichiers s'il le demande
error-camera-in-use = Un autre programme utilise l'appareil photo. Fermez les programmes qui affichent ses photos, puis reconnectez-le
error-camera-not-allowed = Le système n'autorise pas l'accès à l'appareil photo
error-camera-disconnected = La connexion à l'appareil photo a été perdue
error-camera-missing = Cet appareil photo n'est pas connecté : { $camera }. Connectez-le et allumez-le, puis continuez
error-photo-not-on-camera = La photo n'est plus sur l'appareil photo
error-job-missing = Cette importation n'existe plus
error-job-running = Cette importation est déjà en cours
error-job-not-startable = Cette importation est terminée
error-job-version = Cette importation a été enregistrée par une autre version de l'application (format { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Le projet est toujours partagé
error-no-camera-jpeg = Cette photo n'a pas de JPEG de l'appareil photo
error-destination-on-camera = Le dossier de destination se trouve sur un appareil photo ou une carte mémoire
error-camera-not-watchable = Seuls les dossiers peuvent être surveillés, pas les appareils photo
error-relative-destination = Le dossier de destination nécessite un chemin complet
error-nested-rule = Un dossier intelligent ne peut pas être basé sur un autre dossier intelligent
error-no-repair-source = Il n'y a pas d'autre partie de la photo suffisamment grande. Utilisez une taille plus petite
error-repair-not-found = La réparation n'existe plus
error-unknown-denoise-network = Le bruit de cette photo a été supprimé avec une version plus récente de l'application
error-cancelled = Annulé
error-no-subject = Aucun sujet ne ressort à cet endroit. Dessinez le cadre plus près autour de lui ou utilisez le pinceau
error-no-people = Cela n'a pas été trouvé dans la photo. Les personnes doivent être suffisamment grandes et visibles
error-no-faces = Aucun visage n'a été trouvé dans la photo. Ils doivent être suffisamment grands et visibles
error-no-sky = Aucun ciel n'a été trouvé dans cette photo. Utilisez le pinceau ou un dégradé à la place
error-lens-profile-library-full = La bibliothèque de profils d'objectifs a atteint sa limite de fichier ou de taille décodée
error-no-lines = Il n'y a pas assez de lignes claires. Dessinez-en le long des murs ou des bords
error-nothing-to-group = Aucune couche à grouper
error-reimport-changed = L'état du fichier annexe ou du catalogue a changé après l'aperçu de réimportation : { $path }. Prévisualisez à nouveau
error-file-of-other-photo = Ce fichier appartient à une autre photo de la bibliothèque : { $path }
error-different-file = Ce n'est pas la même photo, car son contenu est différent : { $path }
error-different-kind = Un fichier RAW et un autre format ne peuvent pas se remplacer mutuellement : { $path }
error-preset-missing = Le préréglage de développement « { $preset } » n'existe plus
error-camera-ambiguous = Plusieurs appareils photo de ce modèle sont connectés : { $camera }. Ne connectez que le bon
error-not-a-brush = Le composant de masque { $index } n'est pas un pinceau
error-mask-index-out-of-bounds = Index du composant de masque { $index } hors limites
error-layer-not-found = Couche introuvable : { $layer }
error-not-a-group = La couche { $layer } n'est pas un groupe
error-merged-not-added = La photo fusionnée est enregistrée, mais n'a pas pu être ajoutée à la bibliothèque : { $technical-details } ({ $path })
error-camera-reported = L'appareil photo a signalé une erreur : { $technical-details }
error-job-store = La progression de l'importation n'a pas pu être enregistrée : { $technical-details }
error-job-damaged = Le fichier de cette importation est endommagé : { $technical-details }
error-network = Le réseau IA a échoué : { $technical-details }

# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Le fichier de modèle ne peut pas être utilisé : { $problem-kind ->
    [no-templates-to-export] il n'y a aucun modèle à exporter
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] le fichier n'est pas un objet JSON
    [no-valid-format] le fichier n'a pas de format valide
    [wrong-file-kind] il s'agit d'un autre type de fichier
    [no-valid-version] le fichier n'a pas de version valide
    [unsupported-version] version de fichier de modèle de calque { $problem-version } non prise en charge ; { $problem-expected } attendu
    [no-template-array] le fichier n'a pas de tableau de modèles
    [no-templates] le fichier ne contient aucun modèle
    [template-not-object] le modèle { $problem-index } n'est pas un objet JSON
    [template-unknown-fields] le modèle { $problem-index } a des champs inconnus ou manquants
    [name-empty-or-whitespace] modèle { $problem-index } { $problem-name-debug } : le nom est vide ou contient des espaces environnants
    [source-size-invalid] modèle { $problem-index } { $problem-name-debug } : la taille source doit être finie et positive
    [mask-image] modèle { $problem-index } { $problem-name-debug } : { $mask-kind ->
        [no-image] un masque de sujet n'a pas d'image
        [not-an-object] une image de masque de sujet n'est pas un objet
        [no-valid-width] un masque de sujet n'a pas de largeur valide
        [no-valid-height] un masque de sujet n'a pas de hauteur valide
        [invalid-dimensions] dimensions de masque de sujet invalides { $mask-width }×{ $mask-height }
        [no-valid-runs] un masque de sujet n'a pas de séquences valides
        [incomplete-run] un masque de sujet a une séquence incomplète
        [invalid-value] un masque de sujet a une valeur invalide
        [invalid-run-length] un masque de sujet a une longueur de séquence invalide
        [too-large] un masque de sujet est trop grand
        [runs-dont-match-dimensions] les séquences d'un masque de sujet ne correspondent pas à ses dimensions
        [expanded-masks-too-large] les masques développés sont trop grands
        [expanded-masks-exceed-limit] les masques de sujet développés dépassent 64 Mio
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] modèle { $problem-index } { $problem-name-debug } : { $technical-details }
    [settings-outside-layers] modèle { $problem-index } { $problem-name-debug } : le graphe de modification contient des paramètres en dehors de la pile de calques
    [no-layers] modèle { $problem-index } { $problem-name-debug } : le modèle ne contient aucun calque
    [layer-count-mismatch] modèle { $problem-index } { $problem-name-debug } : le nombre de calques ne correspond pas à son graphe de modification
    [edit-graph-validation] modèle { $problem-index } { $problem-name-debug } : { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = « { $name } » ne peut pas être utilisé : { $technical-details }
error-lens-profile-file = « { $name } » ne peut pas être utilisé comme profil d'objectif : { $technical-details }
error-invalid-parameter = Paramètre invalide : { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Impossible de décoder l'image à { $path } : { $technical-details }
error-image-heif = Impossible d'ouvrir { $path } : { $technical-details }
error-image-codec = Impossible de { $operation } { $format } à { $path } : { $technical-details }
error-image-unsupported-format = Format d'image non pris en charge : { $format }
error-image-lens-correction = La correction d'objectif est en dehors de la plage numérique prise en charge
error-image-io = Erreur d'E/S : { $technical-details }
error-image-invalid-dimensions = Dimensions d'image invalides : { $width }x{ $height }
error-image-raw = Impossible de lire le fichier RAW { $path } : { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Choisissez de 2 à { $count } photos
error-merge-not-raw = Seules les photos RAW peuvent être fusionnées. { $name } n'en est pas une
error-merge-other-camera = { $name } provient d'un autre appareil photo
error-merge-other-size = { $name } a une autre taille
error-merge-unknown-exposure = { $name } n'indique pas comment elle a été exposée
error-merge-other-scene = { $name } montre autre chose que les autres photos
error-merge-same-exposure = Les photos ont la même exposition
error-merge-other-focal-length = { $name } a été prise avec une autre distance focale
error-merge-no-overlap = { $name } ne chevauche pas assez les autres photos
error-merge-moved = Les photos ne s'assemblent pas. L'appareil photo a peut-être été déplacé entre elles
error-merge-write = La photo fusionnée n'a pas pu être enregistrée : { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Erreur de base de données : { $technical-details }
error-catalog-not-found = Catalogue introuvable au chemin : { $path }
error-catalog-unsupported-version = La version du schéma du catalogue { $found } est plus récente que la version prise en charge { $supported }
error-catalog-name-exists = Le nom { $name } est déjà utilisé ici
error-catalog-entry-not-found = Dossier ou mot-clé introuvable dans le catalogue
error-catalog-inside-itself = Rien ne peut être déplacé dans lui-même
error-catalog-smart-folder = Un dossier intelligent contient les photos qui correspondent à sa règle, rien d'autre
error-catalog-project-nesting = Un projet doit rester au niveau supérieur, il ne peut pas être déplacé dans un dossier
error-catalog-rule = Impossible de lire ou d'écrire la règle d'un dossier intelligent : { $technical-details }
error-catalog-invalid-keyword = Un mot-clé nécessite un nom sans /
error-catalog-damaged = Le catalogue est endommagé : { $technical-details }
error-catalog-invalid-comment = Commentaire invalide : { $technical-details }
error-catalog-edits-serialization = Impossible de lire ou d'écrire les modifications : Erreur de sérialisation : { $technical-details }
error-catalog-edits-unsupported-edit-version = Impossible de lire ou d'écrire les modifications : Les modifications utilisent le format version { $found }, mais cette application prend en charge jusqu'à { $supported }
error-catalog-edits-unsupported-capture-time-version = Impossible de lire ou d'écrire les modifications : Les détails de date de capture utilisent la version { $found }, mais cette application prend en charge { $supported }
error-catalog-edits-invalid-capture-time-details = Impossible de lire ou d'écrire les modifications : Détails de date de capture invalides : { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Le modèle ne peut pas être utilisé : Erreur de sérialisation : { $technical-details }
error-template-unsupported-edit-version = Le modèle ne peut pas être utilisé : Les modifications utilisent le format version { $found }, mais cette application prend en charge jusqu'à { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = La recherche dans la photo a échoué : { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Agrandir avec l'IA
print-enlarge-hint = Les photos avec moins de pixels que leur impression reçoivent de nouveaux détails d'un réseau sur cet ordinateur, jusqu'à quatre fois la largeur. Prend quelques secondes par photo avec une carte graphique, et des minutes sans.
print-enlarge-count = { $count ->
    [one] Agrandit { $count } photo
   *[other] Agrandit { $count } photos
}
print-enlarge-none = Toutes les photos ont assez de pixels pour cette impression
print-progress-photo = Photo { $current } sur { $total }
print-progress-photo-part = Photo { $current } sur { $total }, { $percent }%
print-progress-pages = Préparation des pages
print-cancel = Annuler
print-cancel-hint = Arrêter sans imprimer ni écrire de fichier
# A button in the status bar. It stops preparing the current print.
print-stop = Arrêter l'impression
print-stopping = Arrêt…
status-print-saved = Enregistré dans { $path }
status-print-sent = Envoyé à { $printer }
status-print-stopped = L'impression a été arrêtée
error-print = Échec de l'impression : { $technical-details }
error-printer-list = Impossible de lister les imprimantes : { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Une impression est encore en cours de préparation
closing-print-waiting = Lumenark se fermera après l'impression
closing-print-hint = Si vous arrêtez maintenant, rien ne sera imprimé ni enregistré.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Sauvegardes du catalogue
backup-content = Une sauvegarde contient votre bibliothèque, toutes les modifications, les préréglages et les paramètres. Également les styles importés, les profils d'appareil photo et d'objectif, les plugins et les profils de couleur que vous avez choisis, mais pas les photos elles-mêmes.
backup-file-filter-catalogs = Catalogues
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] À chaque fois
    [daily] Une fois par jour
    [weekly] Une fois par semaine
   *[never] Jamais
}
backup-interval-hint = Seulement si quelque chose a changé depuis la dernière sauvegarde
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] À la fermeture
    [manual] Manuelle
    [before-restore] Avant la restauration
   *[before-update] Avant une mise à jour
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Style
    [camera-profile] Profil d'appareil photo
   *[plugin] Plugin
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } Ko
backup-size-megabytes = { $size } Mo
backup-ask-when-closing = Demander à la fermeture
backup-ask-me = Me demander
backup-and-keep = et conserver
backup-keep-hint = Les plus anciennes sont supprimées, sauf celles que vous créez ici
backup-folder-button = Dossier…
backup-folder-hint = Choisissez-en un sur un autre lecteur, au cas où celui-ci tomberait en panne
backup-default-folder = Par défaut
backup-back-up-now = Sauvegarder maintenant
backup-no-backups = Aucune sauvegarde dans ce dossier.
backup-restore-button = Restaurer…
backup-restore-from-file = Restaurer depuis un fichier…
backup-restore-from-file-hint = Par exemple après un déplacement vers un autre ordinateur
backup-restore-page-button = Restaurer une sauvegarde…
backup-progress = Sauvegarde du catalogue…
backup-restoring-progress = Restauration du catalogue…
backup-update-progress = Sauvegarde de la bibliothèque avant sa mise à jour…
backup-status-backed-up = Sauvegardé dans { $path }
backup-status-updated = La bibliothèque a été mise à jour pour cette version. Une sauvegarde se trouve dans { $path }
backup-close-hub-recovery = Enregistrez le code de récupération du Hub avant de fermer Lumenark
backup-catalog-restore-hint = Restaurez une sauvegarde pour continuer. Un catalogue endommagé est conservé.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Ce fichier est le catalogue lui-même. Choisissez une sauvegarde
    [backup-missing] La sauvegarde a disparu : { $path }
    [damaged-copy] La copie diffère du fichier original
    [catalog-unsupported-version] La version du schéma du catalogue { $found } est plus récente que la version prise en charge { $supported }
    [catalog-not-found] Catalogue introuvable au chemin : { $path }
    [catalog-in-use] Le catalogue est en cours d'utilisation
    [catalog-damaged] Le catalogue est endommagé : { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Ce fichier est le catalogue lui-même. Choisissez une sauvegarde
    [backup-missing] La sauvegarde a disparu : { $path }
    [damaged-copy] La copie diffère du fichier original
    [catalog-unsupported-version] La version du schéma du catalogue { $found } est plus récente que la version prise en charge { $supported }
    [catalog-not-found] Catalogue introuvable au chemin : { $path }
    [catalog-in-use] Le catalogue est en cours d'utilisation
    [catalog-damaged] Le catalogue est endommagé : { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Impossible de sauvegarder le catalogue : Ce fichier est le catalogue lui-même. Choisissez une sauvegarde
    [backup-missing] Impossible de sauvegarder le catalogue : La sauvegarde a disparu : { $path }
    [damaged-copy] Impossible de sauvegarder le catalogue : La copie diffère du fichier original
    [catalog-unsupported-version] Impossible de sauvegarder le catalogue : La version du schéma du catalogue { $found } est plus récente que la version prise en charge { $supported }
    [catalog-not-found] Impossible de sauvegarder le catalogue : Catalogue introuvable au chemin : { $path }
    [catalog-in-use] Impossible de sauvegarder le catalogue : Le catalogue est en cours d'utilisation
    [catalog-damaged] Impossible de sauvegarder le catalogue : Le catalogue est endommagé : { $technical-details }
   *[raw] Impossible de sauvegarder le catalogue : { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Impossible de lire le dossier de sauvegarde : Ce fichier est le catalogue lui-même. Choisissez une sauvegarde
    [backup-missing] Impossible de lire le dossier de sauvegarde : La sauvegarde a disparu : { $path }
    [damaged-copy] Impossible de lire le dossier de sauvegarde : La copie diffère du fichier original
    [catalog-unsupported-version] Impossible de lire le dossier de sauvegarde : La version du schéma du catalogue { $found } est plus récente que la version prise en charge { $supported }
    [catalog-not-found] Impossible de lire le dossier de sauvegarde : Catalogue introuvable au chemin : { $path }
    [catalog-in-use] Impossible de lire le dossier de sauvegarde : Le catalogue est en cours d'utilisation
    [catalog-damaged] Impossible de lire le dossier de sauvegarde : Le catalogue est endommagé : { $technical-details }
   *[raw] Impossible de lire le dossier de sauvegarde : { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] Le catalogue n'a pas été restauré : Ce fichier est le catalogue lui-même. Choisissez une sauvegarde
    [backup-missing] Le catalogue n'a pas été restauré : La sauvegarde a disparu : { $path }
    [damaged-copy] Le catalogue n'a pas été restauré : La copie diffère du fichier original
    [catalog-unsupported-version] Le catalogue n'a pas été restauré : La version du schéma du catalogue { $found } est plus récente que la version prise en charge { $supported }
    [catalog-not-found] Le catalogue n'a pas été restauré : Catalogue introuvable au chemin : { $path }
    [catalog-in-use] Le catalogue n'a pas été restauré : Le catalogue est en cours d'utilisation
    [catalog-damaged] Le catalogue n'a pas été restauré : Le catalogue est endommagé : { $technical-details }
   *[raw] Le catalogue n'a pas été restauré : { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Catalogue indisponible, les modifications ne seront pas enregistrées : Ce fichier est le catalogue lui-même. Choisissez une sauvegarde
    [backup-missing] Catalogue indisponible, les modifications ne seront pas enregistrées : La sauvegarde a disparu : { $path }
    [damaged-copy] Catalogue indisponible, les modifications ne seront pas enregistrées : La copie diffère du fichier original
    [catalog-unsupported-version] Catalogue indisponible, les modifications ne seront pas enregistrées : La version du schéma du catalogue { $found } est plus récente que la version prise en charge { $supported }
    [catalog-not-found] Catalogue indisponible, les modifications ne seront pas enregistrées : Catalogue introuvable au chemin : { $path }
    [catalog-in-use] Catalogue indisponible, les modifications ne seront pas enregistrées : Le catalogue est en cours d'utilisation
    [catalog-damaged] Catalogue indisponible, les modifications ne seront pas enregistrées : Le catalogue est endommagé : { $technical-details }
   *[raw] Catalogue indisponible, les modifications ne seront pas enregistrées : { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] Le catalogue ne peut pas être ouvert : Ce fichier est le catalogue lui-même. Choisissez une sauvegarde
    [backup-missing] Le catalogue ne peut pas être ouvert : La sauvegarde a disparu : { $path }
    [damaged-copy] Le catalogue ne peut pas être ouvert : La copie diffère du fichier original
    [catalog-unsupported-version] Le catalogue ne peut pas être ouvert : La version du schéma du catalogue { $found } est plus récente que la version prise en charge { $supported }
    [catalog-not-found] Le catalogue ne peut pas être ouvert : Catalogue introuvable au chemin : { $path }
    [catalog-in-use] Le catalogue ne peut pas être ouvert : Le catalogue est en cours d'utilisation
    [catalog-damaged] Le catalogue ne peut pas être ouvert : Le catalogue est endommagé : { $technical-details }
   *[raw] Le catalogue ne peut pas être ouvert : { $technical-details }
}
closing-backup-question = Sauvegarder le catalogue avant de fermer ?
closing-backup-accept = Sauvegarder et fermer
closing-backup-without = Fermer sans sauvegarde
closing-backup-failed-title = Le catalogue n'a pas été sauvegardé
closing-backup-close-anyway = Fermer quand même
closing-export-title = Des photos sont encore en cours d'exportation
closing-export-waiting-current = Lumenark se fermera après la photo actuelle
closing-export-waiting = Lumenark se fermera après l'exportation
closing-export-hint = Si vous arrêtez maintenant, vous pourrez continuer avec le reste la prochaine fois.
closing-work-finish = Terminer, puis fermer
closing-work-stop = Arrêter et fermer
closing-work-cancel-hint = Ne pas fermer
updating-failed-title = La bibliothèque n'a pas été sauvegardée
updating-warning = Cette version de Lumenark doit mettre à jour votre bibliothèque. Les versions plus anciennes ne pourront plus l'ouvrir ensuite, et sans sauvegarde vous ne pourrez pas revenir en arrière.
updating-continue = Mettre à jour sans sauvegarde
updating-close = Fermer Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Restaurer { $name } ?
backup-restore-list-question = Restaurer la sauvegarde du { $time } ?
backup-restore-question-text = La bibliothèque et toutes les modifications reviendront à leur état d'alors. Les changements depuis sont perdus, sauf si vous restaurez la sauvegarde créée maintenant. Les fichiers photo ne changent pas. L'historique d'importation est effacé, y compris les importations non terminées.
backup-restore-accept = Restaurer
backup-restore-with-settings = Restaurer également les paramètres et préréglages
backup-restore-with-settings-hint = Ajoute également les profils de couleur (ICC) manquants. Les paramètres des sauvegardes restent tels quels
backup-restore-missing-add-ons = Les styles, profils d'appareil photo et plugins manquants sont toujours ajoutés.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Catalogue restauré, avec { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . L'endommagé est conservé sous { $damaged }
}{ $settings-kind ->
    [missing] . La sauvegarde ne contient aucun paramètre ni préréglage
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Ajout de { $added ->
        [one] { $added } style, profil ou plugin
       *[other] { $added } styles, profils ou plugins
    }
}
backup-settings-restore-failed = Les paramètres et préréglages n'ont pas été restaurés : { $technical-details }
backup-add-ons-title = Certaines photos peuvent avoir un aspect différent
backup-add-ons-missing-label = Les photos les utilisent, mais ils ne sont pas sur cet ordinateur :
backup-add-ons-missing-help = Importez les styles et profils d'appareil photo sous « Styles » dans Développement, et installez les plugins dans les paramètres. Les photos conservent leurs modifications et retrouveront leur aspect d'avant.
backup-add-ons-failed-label = Ceux-ci sont endommagés dans la sauvegarde ou n'ont pas pu être enregistrés :
backup-add-ons-other-versions-label = Ces plugins sont installés dans une autre version, qui a été conservée :
backup-add-on-failure-look-list = la liste des styles
backup-add-on-failure-plugin-disabled-list = la liste des plugins désactivés
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Détails techniques : { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property } : { $kind ->
    [invalid-value] valeur invalide
    [out-of-range] en dehors de la plage prise en charge
    [duplicate-property] propriété en double
    [unsupported-process-version] version de processus non prise en charge
    [missing-process-version] version de processus manquante
    [conflicting-settings] paramètres en conflit
    [native-graph-present] le graphe de modification Lumenark natif est prioritaire
    [catalog-conflict] les modifications du catalogue nécessitent une confirmation explicite
   *[unsupported-field] champ de développement non pris en charge
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } vidéo
   *[other] { $count } vidéos
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } photo
   *[other] { $photos } photos
} et { $videos ->
    [one] { $videos } vidéo
   *[other] { $videos } vidéos
}

# Generic action labels shared by several Library dialogs.
action-save = Enregistrer
action-add = Ajouter
action-delete = Supprimer
action-edit = Modifier
action-remove = Retirer
action-replace = Remplacer
action-rename = Renommer
action-change = Changer
action-stop = Arrêter
action-merge = Fusionner
library-stopping = Arrêt…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Impossible de lire la bibliothèque : { $technical-details }
library-error-change = Impossible de modifier la bibliothèque : { $technical-details }
library-status-opening-video = Ouverture de { $filename } dans le lecteur vidéo…
library-status-removed-from-folder = Retiré du dossier : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-status-keyword-removed = Mot-clé retiré : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-not-available = La bibliothèque n'est pas disponible. Vous pouvez toujours ouvrir des photos individuelles.
library-open-photo = Ouvrir une photo…
library-no-match = Aucune photo ne correspond au filtre.
library-no-photos-here = Aucune photo ici. Glissez-en sur un dossier pour les ajouter.
library-empty = Votre bibliothèque est vide
library-import-photos = Importer des photos…
library-copy-badge = Copie { $variant }
library-new-feedback-badge = 💬 { $count } nouveau
library-missing = Manquant
library-open = Ouvrir
library-export = Exporter…
library-export-hint = Exporter les photos sélectionnées
library-edits-menu = Modifications
library-edits-menu-hint = Copier et coller des modifications, utiliser des préréglages ou réinitialiser
library-folders-menu = Dossiers
library-change-capture-time = Modifier la date de capture…
library-change-capture-time-hint = Si l'horloge de l'appareil photo était incorrecte
library-remove-from-library = Retirer de la bibliothèque…
library-delete-from-disk = ⚠ Supprimer du disque…
library-delete-from-disk-hint = Déplacer les originaux, fichiers annexes XMP et compagnons RAW+JPEG vers la corbeille du système. Ceci n'est pas un retrait du catalogue uniquement
library-open-hint-video = Lire cette vidéo dans le lecteur par défaut du système
library-open-hint-awaited = Afficher l'aperçu de cette photo
library-open-hint-edit = Modifier cette photo
library-no-preview = Pas d'aperçu
library-missing-codec-heic = { $os ->
    [linux] Les photos HEIC nécessitent libheif avec un décodeur pour HEVC. Sur Fedora, installez libheif-freeworld depuis RPM Fusion ; sur Ubuntu et Debian, libheif1 et libheif-plugin-libde265. Ensuite, redémarrez l'application
    [windows] Les photos HEIC nécessitent « HEIF Image Extensions » et « HEVC Video Extensions » du Microsoft Store. Ensuite, redémarrez l'application
    [macos] Les photos HEIC nécessitent un décodeur HEVC système. Ensuite, redémarrez l'application
   *[other] Les photos HEIC ne peuvent pas être ouvertes sur ce système
}
library-missing-codec-avif = { $os ->
    [linux] Les photos AVIF nécessitent libheif avec un décodeur AV1. Installez libheif et son plugin de décodage AV1 (les noms de paquets varient selon la distribution). Ensuite, redémarrez l'application
    [windows] Les photos AVIF nécessitent libheif avec un décodeur AV1 installé. Ensuite, redémarrez l'application
    [macos] Les photos AVIF nécessitent libheif avec un décodeur AV1 installé. Ensuite, redémarrez l'application
   *[other] Les photos AVIF nécessitent libheif avec un décodeur AV1 installé. Ensuite, redémarrez l'application
}
library-missing-codec-jxl = { $os ->
    [linux] Les photos JPEG XL nécessitent libjxl. Sur Fedora, installez libjxl ; sur Ubuntu et Debian, libjxl0.7 ou libjxl0.11. Ensuite, redémarrez l'application
    [windows] Les photos JPEG XL nécessitent libjxl. Installez la bibliothèque JPEG XL pour votre système d'exploitation, par exemple avec Homebrew sur macOS. Ensuite, redémarrez l'application
    [macos] Les photos JPEG XL nécessitent libjxl. Installez la bibliothèque JPEG XL pour votre système d'exploitation, par exemple avec Homebrew sur macOS. Ensuite, redémarrez l'application
   *[other] Les photos JPEG XL nécessitent libjxl. Installez la bibliothèque JPEG XL pour votre système d'exploitation, par exemple avec Homebrew sur macOS. Ensuite, redémarrez l'application
}
library-missing-codec-webp-decode = { $os ->
    [linux] Les photos WebP nécessitent libwebp. Sur Fedora, installez libwebp ; sur Ubuntu et Debian, libwebp7. Ensuite, redémarrez l'application
    [windows] Les photos WebP nécessitent libwebp. Installez la bibliothèque WebP pour votre système d'exploitation, par exemple avec Homebrew sur macOS. Ensuite, redémarrez l'application
    [macos] Les photos WebP nécessitent libwebp. Installez la bibliothèque WebP pour votre système d'exploitation, par exemple avec Homebrew sur macOS. Ensuite, redémarrez l'application
   *[other] Les photos WebP nécessitent libwebp. Installez la bibliothèque WebP pour votre système d'exploitation, par exemple avec Homebrew sur macOS. Ensuite, redémarrez l'application
}
library-missing-codec-webp-export = { $os ->
    [linux] L'exportation WebP nécessite libwebp et libwebpmux. Sur Fedora, installez libwebp ; sur Ubuntu et Debian, libwebp7 et libwebpmux3. Ensuite, redémarrez l'application
    [windows] L'exportation WebP nécessite libwebp et libwebpmux. Installez les deux bibliothèques WebP pour votre système d'exploitation, par exemple avec Homebrew sur macOS. Ensuite, redémarrez l'application
    [macos] L'exportation WebP nécessite libwebp et libwebpmux. Installez les deux bibliothèques WebP pour votre système d'exploitation, par exemple avec Homebrew sur macOS. Ensuite, redémarrez l'application
   *[other] L'exportation WebP nécessite libwebp et libwebpmux. Installez les deux bibliothèques WebP pour votre système d'exploitation, par exemple avec Homebrew sur macOS. Ensuite, redémarrez l'application
}
library-not-for-videos = Cela fonctionne uniquement avec les photos. Double-cliquez sur une vidéo pour la lire
library-back-to-grid = Retour à la grille (Échap)
library-no-reference-photo = Pas de photo de référence
library-loading = Chargement…
library-reference = Référence
library-candidate = Candidate
library-previous-candidate = Candidate précédente (flèche gauche)
library-next-candidate = Candidate suivante (flèche droite)
library-right-filename = Droite : { $filename }
library-no-photo-selected = Aucune photo sélectionnée
library-back-to-grid-button = Retour à la grille
library-previous-photo = Photo précédente (flèche gauche)
library-next-photo = Photo suivante (flèche droite)
library-position-of = { $position } sur { $total }
library-grid = Grille
library-error-compare-preview = Impossible de mettre à jour l'aperçu de comparaison : { $technical-details }
library-error-preview-update = Impossible de mettre à jour l'aperçu : { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Surveiller un dossier…
library-watch-folder-hint = Importer les nouvelles photos dès qu'elles apparaissent dans un dossier, par exemple lors de la prise de photos avec un appareil connecté
library-find-similar = Rechercher des photos similaires…
library-find-similar-hint = Compare l'apparence des photos affichées, par exemple pour trouver des copies plus petites. Lit chaque photo une fois, ce qui peut prendre du temps, mais rien ne change avant votre décision
library-all-photos = Toutes les photos
library-unsorted = Sans dossier
library-projects = Projets
library-folders = Dossiers
library-keywords = Mots-clés
library-projects-empty = Créez un projet pour regrouper un ensemble de travaux.
library-folders-empty = Créez un dossier, puis glissez-y des photos.
library-keywords-empty = Sélectionnez des photos pour leur ajouter des mots-clés.
library-project-settings-title = Paramètres du projet
library-default-develop-preset = Préréglage de développement par défaut
library-default-develop-preset-hint = Appliqué lorsqu'une photo sans modifications est ouverte dans ce projet
library-export-preset = Préréglage d'exportation
library-export-preset-hint = Appliqué lors de l'exportation de photos de ce projet
library-project-disk-folder = Dossier sur disque
library-project-disk-folder-hint = Pour les fichiers de ce projet, comme les nouvelles photos et exportations. Les fichiers existants restent où ils sont
library-project-disk-folder-none = Aucun. Choisissez un dossier ou entrez son chemin
library-project-disk-folder-note = Il contient uniquement des fichiers. Les modifications, évaluations et mots-clés restent dans la bibliothèque, donc une copie du dossier ne les contient pas.
library-project-originals-name = Sous-dossier pour les nouvelles photos
library-project-exports-name = Sous-dossier pour les exportations
library-project-folder-used = Ce dossier appartient au projet « { $project } », est à l'intérieur de son dossier ou le contient. Choisissez-en un autre.
library-project-folder-names = Les sous-dossiers nécessitent deux noms différents sans caractères comme / ou :
library-project-folder-missing = Ce dossier et celui qui l'entoure n'existent pas, ou leur lecteur n'est pas connecté.
library-project-folder-relative = Entrez le chemin complet du dossier.
library-project-folder-on-camera = Ce dossier se trouve sur un appareil photo ou une carte mémoire. Choisissez-en un sur cet ordinateur ou un autre lecteur.
library-project-folder-failed = Le dossier n'a pas pu être créé : { $technical-details }
library-project-folder-lost = Le dossier de ce projet n'est pas là. Son lecteur n'est peut-être pas connecté. S'il a été déplacé ou renommé, choisissez son nouvel emplacement et enregistrez : les photos avec le même contenu y seront retrouvées.
library-project-all-inside = Toutes les photos de ce projet y sont stockées
library-project-elsewhere = { $count } photos sur { $total } sont stockées ailleurs
library-show-them = Les afficher
library-only-elsewhere = Seules les photos en dehors du dossier sur disque du projet sont affichées
library-show-all-again = Tout afficher
library-status-already-in = Déjà dans { $name }
library-status-added-to = { $count ->
    [one] { $count } photo ajoutée
   *[other] { $count } photos ajoutées
} à { $name }
library-delete-smart-folder-title = Supprimer le dossier intelligent { $name } ?
library-delete-smart-folder-text = { $shared ->
    [yes] Toutes les photos restent dans la bibliothèque. Il n'est plus synchronisé ici, mais reste dans le Hub et sur les autres ordinateurs. Vous pouvez annuler jusqu'à la fermeture de Lumenark.
   *[no] Toutes les photos restent dans la bibliothèque. Vous pouvez annuler jusqu'à la fermeture de Lumenark.
}
library-delete-folder-title = Supprimer le dossier { $name } ?
library-delete-folder-text = { $shared ->
    [yes] Ses sous-dossiers sont également supprimés. Toutes les photos restent dans la bibliothèque. Il n'est plus synchronisé ici, mais reste dans le Hub et sur les autres ordinateurs. Vous pouvez annuler jusqu'à la fermeture de Lumenark.
   *[no] Ses sous-dossiers sont également supprimés. Toutes les photos restent dans la bibliothèque. Vous pouvez annuler jusqu'à la fermeture de Lumenark.
}
library-delete-keyword-title = Supprimer le mot-clé { $name } ?
library-delete-keyword-text = Il est retiré de toutes les photos, avec les mots-clés qu'il contient. Les photos restent dans la bibliothèque. Vous pouvez annuler jusqu'à la fermeture de Lumenark.
library-folders-hint = Les dossiers n'existent que dans Lumenark. Une photo peut être dans plusieurs dossiers et son fichier n'est jamais déplacé
library-keywords-hint = Une photo avec un mot-clé est également trouvée par les mots-clés environnants
library-header-menu-hint = Modifier ce qui est sélectionné ci-dessous
library-header-menu-disabled-hint = Sélectionnez d'abord quelque chose ci-dessous
library-new-folder-hint = Nouveau dossier
library-new-keyword-hint = Nouveau mot-clé
library-shared-project-locked = Vous ne pouvez pas modifier ce projet partagé
library-shared-project-menu = Projet partagé…
library-invite-members = Inviter et membres…
library-members = Membres…
library-sync-now = Synchroniser maintenant
library-stop-sharing = Arrêter le partage…
library-leave = Quitter…
library-share = Partager…
library-edit-rule = Modifier la règle
library-project-settings-menu = Paramètres du projet…
library-import-into-folder = Importer dans le dossier…
library-new-subfolder = Nouveau sous-dossier
library-new-keyword-inside = Nouveau mot-clé à l'intérieur
library-move-to = Déplacer vers
library-top-level = Niveau supérieur
library-merge-into = Fusionner dans
library-merge-into-hint = Remplacer ce mot-clé par un autre sur toutes les photos
library-delete-menu = Supprimer…
library-none-choice = — aucun —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Rechercher
library-at-least = Au moins
library-flag-picks = Sélectionnés
library-flag-none = Aucun drapeau
library-flag-rejects = Rejetés
library-flag-pick = Sélectionner
library-flag-reject = Rejeter
library-date-from = Du
library-date-to = au
library-any-time = N'importe quand
library-last-days = Derniers { $days } jours
library-any-camera = Tout appareil photo
library-any-lens = Tout objectif
library-selected-cameras = { $count } appareils photo
library-selected-lenses = { $count } objectifs
library-clear-filter = Effacer le filtre
library-shown-selected = { $shown } sur { $total } affichées, { $selected } sélectionnées
library-select-all = Tout sélectionner
library-select-none = Tout désélectionner
library-save-as-smart-folder = Enregistrer comme dossier intelligent
library-save-as-smart-folder-hint = Un dossier qui contient toujours les photos affichées et les nouvelles qui correspondent
library-rule-of = Règle de { $name } :
library-rule-hint = Choisissez un dossier ou mot-clé à gauche et un filtre ci-dessus.
library-save-rule = Enregistrer la règle
library-save-rule-disabled-hint = Un dossier intelligent ne peut pas être basé sur un autre dossier intelligent
library-match-all = Tous
library-match-all-hint = Toutes les conditions doivent être remplies (ET)
library-match-any = Au moins un
library-match-any-hint = Au moins une condition peut être remplie (OU)
library-photo-size-hint = Taille des photos
library-second-window-hint = Afficher la photo sélectionnée en grand sur un autre écran
library-second-window = Deuxième fenêtre
library-focus-mode-hint = Afficher uniquement la photo, sans panneaux
library-focus-mode = Mode focus
library-select-photo-first = Sélectionnez d'abord une photo
library-compare = Comparer
library-compare-hint = Comparer deux photos côte à côte
library-loupe = Loupe
library-loupe-hint = Afficher la photo sélectionnée en grand
library-grid-hint = Afficher de petites photos
library-date-hint = Année-mois-jour
library-color-label = { $color ->
    [red] Rouge
    [orange] Orange
    [yellow] Jaune
    [green] Vert
    [blue] Bleu
    [purple] Violet
   *[magenta] Magenta
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Sélectionnez une photo pour l'évaluer ou l'ajouter à des dossiers.
library-double-click-hint = Double-cliquez sur une photo pour la modifier, ou sur une vidéo pour la lire.
library-edits-menu-button = Modifications ⏷
library-folders-menu-button = Dossiers ⏷
library-shared-no-edit = Vous ne pouvez pas modifier certaines de ces photos de projets partagés.
library-suggest-keywords = Suggérer des mots-clés
library-suggest-keywords-hint = Laisser l'IA trouver des mots-clés pour les photos sélectionnées
library-file-missing = Le fichier est manquant
library-file = Fichier
library-jpeg = JPEG
library-taken = Prise le
library-size = Taille
# An example of a keyword below another one.
library-keyword-example-hint = Lieux/Italie
library-keyword-remove-hint = { $path }{ "\u000A" }Cliquer pour retirer
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Nouveau dossier
library-remove-from-folder = Retirer de ce dossier
library-remove-from-folder-hint = La photo reste dans la bibliothèque et dans ses autres dossiers

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Modifier la date de capture de { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-capture-time-originals-stay = Les fichiers originaux restent tels quels.
library-capture-time-local-unchanged = Les valeurs de date et heure locales restent inchangées.
library-unknown = Inconnu
library-new-utc-offset = Nouveau décalage UTC : { $offset }
library-capture-time-restore-original = Restaurer la valeur du fichier original, y compris son décalage et son fuseau.
library-capture-time-offset-error = Entrez un décalage comme +02:00 ou -05:30, ou laissez vide
library-capture-time-exact-error = Entrez une date et heure comme 2025-12-31 18:30:00
library-reset-to-original = Réinitialiser à l'original
library-move-by-amount = Déplacer d'une quantité
library-move-by-amount-hint = Par exemple après un voyage avec le mauvais fuseau horaire
library-later = Plus tard
library-earlier = Plus tôt
library-days = Jours
library-hours = Heures
library-minutes = Minutes
library-seconds = Secondes
library-exact-time-of-photo = Entrez l'heure exacte d'une photo
library-exact-time-hint = Par exemple d'une horloge sur la photo, ou d'un autre appareil photo
library-others-move-same = Les autres se déplacent de la même quantité.
library-year-month-day-hours-minutes = Année-mois-jour heures:minutes
library-change-utc-offset = Modifier le décalage UTC
library-change-utc-offset-hint = Par exemple +02:00 ou -05:30. Les fuseaux nommés ne sont pas convertis.
library-offset-empty-hint = Laissez vide si le décalage est inconnu. Les heures locales restent inchangées.
library-same-offset-all = Le même décalage est appliqué à chaque photo sélectionnée.
library-previous-photo-hint = Photo précédente
library-next-photo-hint = Photo suivante
library-photo = Photo
library-now = Maintenant
library-new = Nouveau
library-stays-as-it-is = Reste tel quel
library-and-more = Et { $count } de plus
library-no-time-to-change = Sans heure à modifier, elles restent donc telles quelles : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-status-capture-time-changed = Date de capture modifiée : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-status-capture-time-offset-changed = Décalage de date de capture modifié : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-status-capture-time-reset = Date de capture réinitialisée : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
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
        [estimated] estimé d'après la modification du fichier
        [edited] modifié
       *[legacy] hérité
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimé d'après la modification du fichier
        [edited] modifié
       *[legacy] hérité
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimé d'après la modification du fichier
        [edited] modifié
       *[legacy] hérité
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimé d'après la modification du fichier
        [edited] modifié
       *[legacy] hérité
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Commentaires
library-comments-multiple = Les commentaires sont modifiés une photo à la fois. Sélectionnez une photo pour lire et écrire ses commentaires.
library-comments-video = Les vidéos n'ont pas de commentaires dans cette version.
library-no-comments-yet = Pas encore de commentaires.
library-comment-signed-hint = Les nouveaux commentaires sont signés « { $author } ». Modifiez le nom dans les paramètres de Collaboration.
library-write-comment = Écrire un commentaire
library-delete-comment-question = Supprimer ce commentaire ?
library-status-comment-added = Commentaire ajouté
library-status-comment-saved = Commentaire enregistré
library-status-comment-deleted = Commentaire supprimé

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Titre
    [caption] Légende
    [creator] Créateur
   *[copyright] Copyright
}
library-description-field-in-text = { $field ->
    [title] titre
    [caption] légende
    [creator] créateur
   *[copyright] copyright
}
library-gps-location-in-text = Position GPS
library-custom-field = Champ personnalisé
library-custom-field-in-text = « { $name } »
library-remove-field-hint = Retirer le { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Titre
        [caption] Légende
        [creator] Créateur
        [location] GPS
       *[copyright] Copyright
    }
    [custom] { $name }
   *[custom-missing] Champ personnalisé
} modifié : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-remove-field-question = Retirer le { $field } de { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} ?
library-replace-field-question = Remplacer le { $field } de { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} ?
library-description-question-text = Certaines en ont déjà un.
library-fill-creator-copyright = Remplir créateur et copyright
library-fill-creator-copyright-hint = Utiliser les textes des paramètres là où ils manquent
library-status-creator-copyright-changed = Créateur et copyright : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} modifiées
library-custom-fields-button = Champs personnalisés…
library-custom-fields-hint = Ajouter des champs pour d'autres informations, comme un client ou un numéro de mission
library-fill-in-menu = Remplir ⏷
library-fill-in-hint = Utiliser un modèle pour les champs personnalisés qui n'ont pas encore de valeur
library-status-template-nothing = { $name } : il n'y avait rien à remplir
library-status-template-changed = { $name } : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} modifiées
library-error-gps-location = Ce n'est pas une position GPS : utilisez des degrés comme 48.505, 2.26
library-different-values = Valeurs différentes
library-location-hint = Comme 48.505, 2.26
library-error-find-photos-without-metadata = Impossible de trouver les photos sans métadonnées : { $technical-details }
library-error-read-photos-metadata = Impossible de lire les métadonnées des photos : { $technical-details }
library-template-added-hint = Ajouté aux photos importées qui n'ont pas de créateur ou de copyright.
library-your-name-hint = Votre nom
library-copyright-hint = © { "{year}" } Votre nom
library-year-hint = { "{year}" } est l'année à laquelle une photo a été prise.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Fusionner en HDR…
library-merge-to-hdr-hint = Crée une photo à partir de photos RAW de la même scène avec des expositions différentes. Elle a des détails dans les parties claires et sombres et peut être modifiée comme une photo RAW
library-merge-to-panorama = Fusionner en panorama…
library-merge-to-panorama-hint = Crée une photo large à partir de photos RAW qui se chevauchent. Elle peut être modifiée comme une photo RAW
library-status-merge-wait = Attendez que les autres photos soient fusionnées
library-status-merge-select-two = Sélectionnez au moins deux photos différentes
library-merge-title = Fusionner { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} en { $kind ->
    [hdr] HDR
   *[panorama] panorama
}
library-merge-saved-as = Elle est enregistrée comme fichier DNG à côté des photos. Elles restent telles quelles.
library-merge-problem-raw-only = Seules les photos RAW peuvent être fusionnées
library-merge-problem-too-many = Sélectionnez au maximum { $max } photos
library-merge-problem-cameras = Les photos proviennent d'appareils photo différents
library-status-merging = Fusion des photos…
library-status-merging-stopped = La fusion a été arrêtée
library-error-merge = Impossible de fusionner les photos : { $technical-details }
library-merge-progress = Fusion des photos
library-hdr-description = La nouvelle photo ressemble à celle avec l'exposition médiane, mais conserve les détails dans les parties claires et sombres. Dans Développement, baissez l'Exposition et montez les Ombres pour les montrer.
library-hdr-align = Aligner les photos
library-hdr-align-hint = Pour les photos prises sans trépied
library-hdr-remove-movement = Supprimer le mouvement
library-hdr-remove-movement-hint = Utilise uniquement une photo où quelque chose a bougé, par exemple des personnes ou des feuilles
library-panorama-description = Les photos doivent se chevaucher, idéalement d'un tiers, et être prises depuis le même endroit. Leur ordre n'importe pas.
library-projection = Projection
library-projection-name = { $projection ->
    [automatic] Automatique
    [perspective] Perspective
    [cylinder] Cylindre
   *[sphere] Sphère
}
library-projection-hint = { $projection ->
    [automatic] Choisit la projection selon ce que les photos montrent
    [perspective] Toutes les lignes droites restent droites. Pour les vues étroites
    [cylinder] Les lignes verticales restent droites. Pour les vues larges
   *[sphere] Pour les vues larges et hautes, jusqu'à tout autour
}
library-panorama-crop = Recadrer les bords vides
library-panorama-crop-hint = Les bords d'un panorama ne sont pas droits. Sans cela, les parties autour sont noires
library-status-merged = Fusionné en { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } photo n'a pas pu
       *[other] { $not-aligned } photos n'ont pas pu
    } être alignée
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Rechercher un fichier manquant…
library-find-missing-file-hint = Choisissez où se trouve le fichier maintenant. Les autres photos manquantes déplacées de la même manière seront également trouvées
library-search-folder-button = Rechercher un dossier pour les fichiers manquants…
library-search-folder-hint = Recherche tous les fichiers manquants de la bibliothèque dans un dossier et ses sous-dossiers, par nom et contenu
library-missing-files = Fichiers manquants : { $count }
library-missing-files-hint = Leurs fichiers ont été déplacés, renommés ou supprimés, ou leur disque n'est pas connecté
library-show-only-these = Afficher uniquement celles-ci
library-status-wait-search-import = Attendez que la recherche ou l'importation en cours soit terminée
library-status-looking-for-missing = Recherche de fichiers manquants…
library-error-check-files = Impossible de vérifier les fichiers : { $technical-details }
library-error-no-file-found = Aucun fichier n'a été retrouvé : { $technical-details }
library-stop-search = Arrêter la recherche
library-progress-of = { $done } sur { $total }
library-status-search-result = { $state ->
    [stopped] Recherche arrêtée
   *[finished] Recherche terminée
} : { $found ->
    [one] { $found } photo
   *[other] { $found } photos
} retrouvée(s){ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG de photos RAW
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } toujours manquante(s)
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } non lu(s)
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { " : " }{ $technical-details }
}
library-find-file-dialog-title = Rechercher { $name }
library-search-folder-dialog-title = Rechercher un dossier pour les fichiers manquants

# Library RAW+JPEG pairs.
library-combine-pairs = Combiner RAW et JPEG
library-combine-pairs-hint = Les photos RAW et JPEG ou HEIC sélectionnées avec le même nom deviennent une seule photo, si elles sont dans le même dossier ou ont été prises au même moment. Les fichiers restent où ils sont
library-separate-pairs = Séparer RAW et JPEG
library-separate-pairs-hint = Le JPEG devient une photo à part entière, avec les mêmes métadonnées mais sans modifications
library-error-find-pairs = Impossible de trouver les paires RAW et JPEG : { $technical-details }
library-status-pairs-not-combined-copies = Non combinées, car le JPEG a des copies virtuelles. Retirez-les d'abord
library-status-pairs-none-selected = Aucune photo RAW et JPEG avec le même nom n'est sélectionnée
library-status-pairs-combined = RAW et JPEG combinés : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-error-combine-pairs = Impossible de combiner RAW et JPEG : { $technical-details }
library-pair-question-title = Combiner RAW et JPEG de { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} ?
library-pair-question-text = La photo RAW et la photo JPEG ont des évaluations, étiquettes, drapeaux ou textes différents, ou le JPEG a des modifications. Lesquelles voulez-vous conserver ? Les mots-clés et dossiers des deux sont conservés.
action-combine = Combiner
library-pair-raw-choice = Ceux de la photo RAW
library-pair-raw-hint = Les modifications de la photo JPEG sont supprimées. Cela ne peut pas être annulé.
library-pair-jpeg-choice = Ceux de la photo JPEG
library-pair-jpeg-hint = Si elle a des modifications, elles remplacent celles de la photo RAW, qui restent dans l'historique. Elles peuvent avoir un aspect différent sur une photo RAW.
library-error-separate-pairs = Impossible de séparer RAW et JPEG : { $technical-details }
library-status-pairs-separated = RAW et JPEG séparés : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } échec
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { " : " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Recherche de photos similaires…
library-error-find-similar = Impossible de trouver les photos similaires : { $technical-details }
library-similar-photos-button = Photos similaires : { $count ->
    [one] { $count } groupe
   *[other] { $count } groupes
}…
library-show-kept-button = Afficher { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} conservée(s) auparavant…
library-show-kept-hint = Décider à nouveau des photos similaires que vous vouliez conserver
library-similar-stop-hint = Les photos déjà comparées ne sont pas relues la prochaine fois
library-similar-progress-hint = Recherche de photos similaires
library-status-similar-found = { $state ->
    [stopped] Recherche de photos similaires arrêtée. La prochaine continuera là
    [no-new] Aucune nouvelle photo similaire parmi { $count ->
        [one] { $count } photo
       *[other] { $count } photos
    }
    [none] Aucune photo similaire parmi { $count ->
        [one] { $count } photo
       *[other] { $count } photos
    }
   *[found] { $groups ->
        [one] { $groups } groupe
       *[other] { $groups } groupes
    } de photos similaires parmi { $count ->
        [one] { $count } photo
       *[other] { $count } photos
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } conservée(s) auparavant
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } n'a(ont) pas pu être comparée(s)
}
library-similar-choice-name = { $choice ->
    [skip] Retirer
    [replace] Remplacer
   *[keep-both] Conserver les deux
}
library-similar-choice-description = { $choice ->
    [skip] Conserver uniquement la photo de gauche
    [replace] Fichier de la photo de droite, modifications de celle de gauche
   *[keep-both] Les deux restent et ne sont plus trouvées ensemble
}
library-similar-choice-key-hint = { $choice ->
    [skip] La photo de droite est retirée de la bibliothèque lorsque vous l'appliquez.
    [replace] La photo de gauche conserve tout sauf son fichier. L'entrée de droite est retirée avec ses propres modifications. Le fichier précédent reste sur le disque.
   *[keep-both] Jusqu'à ce que l'une d'elles reçoive un autre fichier.
} Touche également { $number }
library-similar-choice-disabled-hint = Un fichier RAW et un autre format ne peuvent pas se remplacer mutuellement, ni les photos composées d'un fichier RAW et d'un fichier JPEG
library-similar-kept-before = Conservée auparavant
library-similar-undecided = Indécise
library-similar-stays = Reste
library-similar-similar = Similaire
library-similar-better-hint = Elle reste à la place de la photo de gauche, et vous déciderez de celle-ci plus tard
library-similar-remove-rest = Retirer le reste
library-similar-remove-rest-hint = Retirer toutes les photos de ce groupe sur lesquelles vous ne vous êtes pas décidé. Rien ne se passe avant que vous n'appliquiez vos choix
library-similar-measuring = Comparaison de la netteté…
library-similar-undecided-count = { $count } indécise(s)
library-similar-apply = Appliquer les choix
library-similar-apply-confirm = Appliquer les choix…
library-similar-apply-disabled-hint = Il n'y a pas encore de choix. Les photos indécises restent
library-similar-decisions-summary = Retirer : { $removed } · Remplacer : { $replaced } · Conserver : { $kept }
library-status-similar-applied = Photos similaires : { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } remplacée(s)
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } retirée(s)
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } conservée(s)
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } photo utilisera
       *[other] { $replaced } photos utiliseront
    } un autre fichier et conservera les modifications.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } photo sera retirée
       *[other] { $removed } photos seront retirées
    }, avec copies virtuelles, modifications, évaluations et mots-clés.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } photo sera conservée
       *[other] { $kept } photos seront conservées
    }, et ne sera plus trouvée comme similaire.
}
library-similar-close-question = Fermer sans appliquer { $count ->
    [one] { $count } choix
   *[other] { $count } choix
} ?
library-similar-close-text = Toutes les photos restent telles quelles.
action-close = Fermer
library-similar-apply-question = Appliquer { $count ->
    [one] { $count } choix
   *[other] { $count } choix
} ?
action-apply = Appliquer
library-similar-undo-hint = Vous pouvez annuler cela jusqu'à la fermeture de Lumenark.
library-similar-undo-hover-hint = Vous pouvez annuler cela jusqu'à la fermeture de Lumenark
library-similar-show-kept-button = Afficher { $count } conservée(s) auparavant…
library-similar-show-kept-hint = Rechercher à nouveau, avec les photos similaires que vous vouliez conserver
library-similar-keep-files = Conserver les fichiers retirés sur le disque
library-similar-trash-files = Déplacer les fichiers retirés vers la corbeille
library-similar-trash-warning = ⚠ Les originaux, fichiers annexes XMP et fichiers JPEG des photos RAW quittent leurs dossiers. Vous ne pouvez pas annuler cela, et les modifications antérieures de la bibliothèque ne pourront pas non plus être annulées ensuite
library-status-similar-wait-loaded = Attendez que les deux photos soient chargées, puis réessayez
library-error-similar-save-edits = Rien n'a changé, car l'enregistrement des modifications a échoué : { $technical-details }
library-similar-all-photos = Toutes les photos
library-similar-all-photos-hint = Retour à toutes les photos (Échap)
library-similar-group-of = Groupe { $group } sur { $groups }, { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-similar-identical = Les fichiers sont identiques
library-similar-look-alike = Elles se ressemblent. Cela peut être une copie ou une autre photo du même sujet
library-similar-not-compared = Non comparée(s) : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-similar-missing-files = Fichiers manquants : { $count }
library-similar-not-read = Non lue
library-similar-apply-first = Appliquez d'abord vos choix
library-similar-video = Vidéo

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Annuler
library-redo = Rétablir
library-undo-hint = { $travel ->
    [undo] Annuler
   *[redo] Rétablir
} : { $step ->
    [add-to-folder] Ajout à un dossier
    [remove-from-folder] Retrait d'un dossier
    [create-folder] Création d'un dossier
    [create-smart-folder] Création d'un dossier intelligent
    [create-project] Création d'un projet
    [project-settings] Paramètres du projet
    [change-smart-folder] Modification d'un dossier intelligent
    [move-folder] Déplacement d'un dossier
    [rename-folder] Renommage d'un dossier
    [delete-folder] Suppression d'un dossier
    [add-keyword] Ajout d'un mot-clé
    [create-keyword] Création d'un mot-clé
    [remove-keyword] Retrait d'un mot-clé
    [rename-keyword] Renommage d'un mot-clé
    [move-keyword] Déplacement d'un mot-clé
    [merge-keywords] Fusion de mots-clés
    [delete-keyword] Suppression d'un mot-clé
    [custom-field] Champ personnalisé
    [metadata-template] Modèle de métadonnées
    [remove-from-library] Retrait de la bibliothèque
    [resolve-similar] Décision sur des photos similaires
    [rating] Évaluation
    [label] Étiquette
    [flag] Drapeau
    [title] Titre
    [caption] Légende
    [creator] Créateur
    [copyright] Copyright
    [location] Emplacement
    [creator-and-copyright] Créateur et copyright
    [capture-time] Date de capture
    [capture-time-offset] Décalage de date de capture
    [import] Importation
   *[reset-capture-time] Réinitialisation de la date de capture
}
library-nothing-to-undo = { $travel ->
    [undo] Rien à annuler
   *[redo] Rien à rétablir
}
library-status-nothing-to-travel = { $travel ->
    [undo] Rien à annuler dans la bibliothèque
   *[redo] Rien à rétablir dans la bibliothèque
}
library-status-travel = { $verb ->
    [undo] Annulé
   *[redo] Rétabli
} : { $step ->
    [add-to-folder] Ajout à un dossier
    [remove-from-folder] Retrait d'un dossier
    [create-folder] Création d'un dossier
    [create-smart-folder] Création d'un dossier intelligent
    [create-project] Création d'un projet
    [project-settings] Paramètres du projet
    [change-smart-folder] Modification d'un dossier intelligent
    [move-folder] Déplacement d'un dossier
    [rename-folder] Renommage d'un dossier
    [delete-folder] Suppression d'un dossier
    [add-keyword] Ajout d'un mot-clé
    [create-keyword] Création d'un mot-clé
    [remove-keyword] Retrait d'un mot-clé
    [rename-keyword] Renommage d'un mot-clé
    [move-keyword] Déplacement d'un mot-clé
    [merge-keywords] Fusion de mots-clés
    [delete-keyword] Suppression d'un mot-clé
    [custom-field] Champ personnalisé
    [metadata-template] Modèle de métadonnées
    [remove-from-library] Retrait de la bibliothèque
    [resolve-similar] Décision sur des photos similaires
    [rating] Évaluation
    [label] Étiquette
    [flag] Drapeau
    [title] Titre
    [caption] Légende
    [creator] Créateur
    [copyright] Copyright
    [location] Emplacement
    [creator-and-copyright] Créateur et copyright
    [capture-time] Date de capture
    [capture-time-offset] Décalage de date de capture
    [import] Importation
   *[reset-capture-time] Réinitialisation de la date de capture
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }plus rien à modifier
   *[count] { ", " }{ $count ->
        [one] { $count } photo
       *[other] { $count } photos
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Annuler l'importation de { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} ?
library-undo-import-text = Elles sont retirées de la bibliothèque, avec tout ce que vous avez modifié depuis l'importation. Leurs fichiers restent sur le disque, et les photos que la bibliothèque avait avant restent telles quelles. Rétablir ramène tout, jusqu'à ce que vous modifiiez autre chose dans la bibliothèque ou fermiez Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Les autres avec un projet partagé sont prévenus, et leurs fichiers restent également.
   *[told-and-deleted] { " " }Les autres avec le projet partagé sont prévenus, et les fichiers qu'ils ont reçus vont à leur corbeille.
}
library-undo-import-confirm = Annuler l'importation
library-undo-import-decline = Conserver les photos
library-remove-question = Retirer { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} de la bibliothèque ?
library-remove-text = Leurs modifications, évaluations et mots-clés sont supprimés. Vous pouvez annuler cela jusqu'à la fermeture de Lumenark. Les fichiers restent sur le disque. Pour masquer des photos uniquement ici, retirez-les du dossier à la place.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Les autres avec un projet partagé sont prévenus, et leurs fichiers restent également.
   *[told-and-deleted] { " " }Les autres avec le projet partagé sont prévenus, et les fichiers qu'ils ont reçus vont à leur corbeille.
}
library-remove-confirm = Retirer de la bibliothèque
library-status-removed-from-library = { $count ->
    [one] { $count } photo retirée
   *[other] { $count } photos retirées
} de la bibliothèque
library-error-save-edits = Impossible d'enregistrer les modifications : { $technical-details }
library-trash-question = Déplacer { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} vers la corbeille ?
library-trash-text = Les photos originales, les fichiers annexes XMP existants (les deux conventions de nommage) et les compagnons RAW+JPEG avec leurs fichiers annexes seront déplacés vers la corbeille du système, pas effacés définitivement. Après le déplacement réussi de tous les fichiers d'une photo, ses entrées de catalogue, modifications, évaluations et mots-clés sont retirés. Les originaux partagés avec des copies virtuelles non sélectionnées sont ignorés. Si des importations, dossiers surveillés, exportations, écritures de fichiers annexes ou chargements de photos sont actifs, Lumenark vous demande d'attendre et de réessayer. Lumenark ne peut pas annuler cette action et efface l'historique d'annulation/rétablissement de la bibliothèque. Si un fichier échoue, les fichiers précédents peuvent déjà être dans la corbeille ; le rapport les liste. Récupérez via le système et réimportez{ $note-kind ->
    [zero] { "" }
    [told] { " " }Les autres avec un projet partagé sont prévenus, et leurs fichiers restent également.
   *[told-and-deleted] { " " }Les autres avec le projet partagé sont prévenus, et les fichiers qu'ils ont reçus vont à leur corbeille.
}
action-move-to-trash = Déplacer vers la corbeille
library-trash-warning = ⚠ Les fichiers quittent leurs dossiers actuels. Ceci est séparé du retrait du catalogue uniquement
library-error-trash-save-edits = Les fichiers n'ont pas été déplacés car l'enregistrement des modifications a échoué : { $technical-details }
library-error-files-not-moved-busy = Les fichiers n'ont pas été déplacés : Attendez que les importations, dossiers surveillés, exportations, écritures de fichiers annexes et chargements de photos soient terminés, puis réessayez
library-status-trash = { $removed-kind ->
    [zero] Aucune photo retirée de la bibliothèque
   *[nonzero] { $removed ->
        [one] { $removed } photo déplacée
       *[other] { $removed } photos déplacées
    } vers la corbeille
}{ $failed-kind ->
    [zero] { " (" }{ $files } fichiers{ ")" }
   *[nonzero] { " ; " }{ $failed ->
        [one] { $failed } photo a échoué
       *[other] { $failed } photos ont échoué
    }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { " : " }{ $problem-kind ->
        [refresh-failed] Les fichiers ont été déplacés, mais l'actualisation de la bibliothèque a échoué : { $technical-details }
        [recheck-photo-failed] Impossible de revérifier la photo avant le traitement : { $technical-details }
        [changed-before-processing] Le catalogue ou les fichiers ont changé avant le traitement. Ses entrées ont été conservées ; réessayez l'action de corbeille
        [catalog-changed-during-move] Le catalogue a changé pendant le déplacement des fichiers. Ses entrées ont été conservées ; aucun autre fichier n'a été déplacé
        [recheck-catalog-failed] Impossible de revérifier le catalogue pendant le déplacement des fichiers : { $technical-details }. Ses entrées ont été conservées ; aucun autre fichier n'a été déplacé
        [move-failed] Impossible de déplacer { $problem-path } vers la corbeille : { $technical-details }
        [catalog-changed-retry] Le catalogue a changé pendant le déplacement des fichiers. Ses entrées ont été conservées ; réessayez l'action de corbeille
        [catalog-remove-failed] Les fichiers ont été déplacés vers la corbeille, mais le retrait des entrées du catalogue a échoué : { $technical-details }
        [same-file-as-companion] L'original et son compagnon sont le même fichier
        [compare-companion-failed] Impossible de comparer l'original et son compagnon : { $technical-details }
        [inspect-sidecars-failed] Impossible d'inspecter les fichiers annexes pour { $problem-path } : { $technical-details }
        [sidecar-cataloged-as-photo] Le fichier annexe { $problem-path } est également catalogué comme photo { $problem-other }
        [check-sidecar-cataloged-failed] Impossible de vérifier si le fichier annexe { $problem-path } est catalogué : { $technical-details }
        [check-sidecar-ownership-failed] Impossible de vérifier la propriété du fichier annexe pour { $problem-path } : { $technical-details }
        [sidecar-shared] Le fichier annexe { $problem-path } est également utilisé par { $problem-other } ; sélectionnez chaque photo qui le partage
        [file-shared] { $problem-path } est également utilisé par { $problem-other } (ID de catalogue { $problem-catalog-id }). Sélectionnez chaque copie virtuelle et référence avant de le déplacer vers la corbeille
        [not-regular-file] { $problem-path } n'est pas un fichier régulier
        [file-missing] { $problem-path } est manquant
        [file-inaccessible] { $problem-path } ne peut pas être accédé : { $technical-details }
        [check-shared-failed] Impossible de vérifier si { $problem-path } est partagé : { $technical-details }
        [duplicate-path-in-plan] { $problem-path } a plus d'un chemin dans le plan de suppression ; aucun fichier n'a été déplacé pour les unités concernées
        [same-file-check-failed] Impossible de vérifier si { $problem-path } et { $problem-other } sont le même fichier : { $technical-details } ; aucun fichier n'a été déplacé pour les unités concernées
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ L'action de corbeille nécessite une attention
library-trash-report-text = Les photos en échec restent dans la bibliothèque. Les fichiers déjà déplacés sont dans la corbeille du système et ne peuvent pas être restaurés par Lumenark
library-trash-see-report = Voir le rapport

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Enregistrer les modifications et métadonnées dans le fichier annexe
library-save-sidecars-hint = Crée ou met à jour un fichier XMP à côté de chaque photo. D'autres applications peuvent y lire les évaluations, mots-clés, titres et plus. Les modifications sont incluses, mais seule Lumenark les comprend
library-reimport-sidecars = Réimporter les métadonnées depuis le fichier annexe…
library-error-find-sidecar-changes = Impossible de trouver les changements pour les fichiers annexes : { $technical-details }
library-error-write-sidecars = Impossible d'écrire les fichiers annexes : { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } fichier annexe non écrit, voir les paramètres
   *[other] { $count } fichiers annexes non écrits, voir les paramètres
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { " : " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } fichier annexe avec d'autres métadonnées non écrasé, voir les paramètres
   *[other] { $count } fichiers annexes avec d'autres métadonnées non écrasés, voir les paramètres
}
library-error-sidecars-save-edits = Fichiers annexes non enregistrés, car l'enregistrement des modifications a échoué : { $technical-details }
library-status-saving-sidecars = Enregistrement des fichiers annexes…
library-error-save-sidecars = Impossible d'enregistrer les fichiers annexes : { $technical-details }
library-status-sidecars-saved = Fichiers annexes : { $saved } enregistré(s){ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } sans rien à enregistrer
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } non enregistré(s), car les copies virtuelles n'ont pas de fichier annexe
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } avec d'autres métadonnées non écrasées
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } échec
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { " : " }{ $technical-details }
}
library-overwrite-question = Écraser les fichiers annexes de { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} ?
library-overwrite-text = Ces fichiers contiennent des évaluations, mots-clés, titres ou modifications qui ne sont pas dans la bibliothèque. Ces valeurs standard peuvent être perdues si vous écrasez les fichiers. Pour les conserver, annulez et réimportez d'abord les métadonnées. Les modifications d'autres applications restent dans les fichiers. Les commentaires inconnus ou plus récents bloquent encore l'écrasement ; réimportez-les explicitement pour que les fils de discussion puissent être fusionnés.
action-overwrite = Écraser
library-error-overwrite-sidecars = Impossible d'écraser les fichiers annexes : { $technical-details }
library-overwrite-sidecars-question = Écraser les fichiers annexes ?
library-overwrite-sidecars-text = Les évaluations, mots-clés, titres et autres valeurs standard qui n'existent que dans ces fichiers peuvent être perdus. Les modifications d'autres applications restent dans les fichiers. Les commentaires inconnus ou plus récents bloquent encore l'écrasement et nécessitent une réimportation explicite pour que les fils de discussion puissent être fusionnés.
library-reimport-question = Réimporter les métadonnées depuis les fichiers annexes ?
library-reimport-text = Les métadonnées standard dans la bibliothèque, comme les évaluations et mots-clés, sont remplacées par celles des fichiers annexes XMP. Cela ne peut pas être annulé. Les modifications ne sont remplacées que si Lumenark les a écrites, et restent dans l'historique. Les commentaires sont fusionnés par ID stable et révision au lieu d'être remplacés ; les enveloppes de commentaires illisibles sont signalées et ne sont pas partiellement importées.
action-reimport = Réimporter
library-reimport-preview-question = Réimporter { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} ?
library-reimport-preview-text = Les métadonnées standard et personnalisées sont remplacées par cette réimportation. Les commentaires sont fusionnés par ID stable et révision, donc les entrées uniques à chaque côté survivent ; une enveloppe illisible est signalée sans importer partiellement ses entrées. Examinez les mappages de développement étrangers et tous les problèmes de compatibilité. Les mappages étrangers confirmés ne modifient que leurs contrôles globaux correspondants ; les modifications de développement non liées et le XMP étranger sont préservés.
library-error-preview-reimport = Impossible de prévisualiser la réimportation : { $technical-details }
library-error-reimport = Impossible de réimporter les métadonnées : { $technical-details }
library-status-reimport = Métadonnées : { $replaced } réimportée(s){ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } sans fichier annexe
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } sans modifications, qui appartiennent à une copie supprimée
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } mappages de développement étrangers
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } avec commentaires non importés
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } échec
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { " : " }{ $technical-details }
}
library-sidecar-native-graph = Le graphe Lumenark natif est prioritaire sur les paramètres étrangers.
library-sidecar-custom-metadata = Métadonnées personnalisées
library-sidecar-custom-metadata-issue = { $field } : { $kind ->
    [invalid-envelope] Enveloppe de métadonnées personnalisées invalide
    [unsupported-version] Version de métadonnées personnalisées non prise en charge
    [invalid-definition] Définition de champ personnalisé invalide
    [unsupported-definition] Définition de champ personnalisé non prise en charge
    [definition-conflict] Définition de champ personnalisé en conflit
    [duplicate-field] Champ personnalisé en double
   *[invalid-value] Valeur de champ personnalisé invalide
}
library-sidecar-comments-not-imported = Commentaires non importés : { $reason }
library-sidecar-assumed-process = Processus 2012 supposé
library-sidecar-unknown-process = inconnu
library-sidecar-mapping-summary = { $source } — mappage v{ $mapping-version }, processus { $process }. Les mappages de paramètres ne garantissent pas l'identité des pixels.
library-sidecar-not-read = Fichiers annexes non lus
library-sidecar-settings-text = Écrire des fichiers annexes XMP à côté des photos
library-sidecar-settings-hint = D'autres applications peuvent y lire les évaluations, mots-clés, titres et plus. Les modifications sont incluses, mais seule Lumenark les comprend. Cela crée également des fichiers pour les photos déjà dans la bibliothèque.
library-sidecar-naming = Noms des nouveaux fichiers
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Écriture des fichiers annexes…
library-sidecar-missing-photos = { $count ->
    [one] { $count } photo introuvable. Connectez son lecteur pour écrire les fichiers annexes.
   *[other] { $count } photos introuvables. Connectez leur lecteur pour écrire les fichiers annexes.
}
library-sidecar-not-written = Non écrit
library-sidecar-unread-title = Contiennent des métadonnées qui ne sont pas dans la bibliothèque
library-sidecar-unread-hint = Pour les conserver, sélectionnez les photos dans la bibliothèque et réimportez leurs métadonnées.
action-try-again = Réessayer
library-sidecar-overwrite = Écraser…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Nouveau retour des galeries : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-error-feedback-ask = Impossible de demander le retour des galeries : { $technical-details }
library-error-feedback-store = Impossible d'enregistrer un changement : { $technical-details }
library-status-feedback-hidden = Les visiteurs ne le voient plus
library-status-feedback-shown = Les visiteurs le voient à nouveau
library-error-feedback-change-visible = Impossible de modifier ce que les visiteurs voient : { $technical-details }
library-error-feedback-change-visible-not-found = Impossible de modifier ce que les visiteurs voient : Le Hub n'a pas pu le faire : Le Hub ne le connaît pas
library-status-feedback-one-new = Un nouveau commentaire ou évaluation dans vos galeries
library-status-feedback-new = { $count } nouveaux commentaires ou évaluations dans vos galeries
library-error-feedback-store-gallery = Impossible d'enregistrer le retour d'une galerie : { $technical-details }
library-error-feedback-read = Impossible de lire le retour des galeries : { $technical-details }
library-error-feedback-store-seen = Impossible d'enregistrer ce que vous avez vu : { $technical-details }
library-status-feedback-busy = Lumenark interroge le Hub. Réessayez dans un moment
library-status-feedback-connect-hub = Connectez-vous d'abord au Hub, dans Paramètres sur la page Collaboration
library-feedback-from-galleries = Des galeries
library-feedback-average = ★ { $average } de { $count } visiteurs
action-use = Utiliser
library-feedback-use-hint = Donner la même chose à la photo vous-même
library-feedback-used-hint = La photo a la même chose de votre part
library-feedback-visitor = Visiteur
library-feedback-author-hint = « { $author } », un visiteur de la galerie « { $gallery } », { $time }
library-feedback-new-badge = Nouveau
library-feedback-gallery = Galerie « { $gallery } »
library-feedback-hidden = Masqué
action-show-again = Afficher à nouveau
library-feedback-show-again-hint = Tous les visiteurs de la galerie le voient à nouveau
action-hide = Masquer
library-feedback-hide-hint = Aucun visiteur de la galerie ne le voit plus

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Vous n'avez plus accès à « { $name } ». Il reste sur cet ordinateur jusqu'à ce que vous le supprimiez
library-status-received-changes = Modifications reçues de { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} dans « { $name } »
library-status-removed-for-everyone = Quelqu'un a retiré { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} pour tout le monde. Les fichiers sont dans la corbeille
library-error-read-shared-projects = Impossible de lire les projets partagés : { $technical-details }
library-error-shared-not-synced = Les projets partagés ne sont pas synchronisés : { $technical-details }
library-shared-removed-by = { $by } a retiré cette photo du projet partagé
library-shared-removed-note = Elle est toujours sur cet ordinateur. Ce que vous en faites n'est pas envoyé aux autres.
library-shared-removed-hint = Ses modifications partagées, évaluations et descriptions ont été réinitialisées
library-shared-bring-back = Ramener les modifications
library-shared-remove-here = Retirer ici aussi…
library-shared-newer-edits = Quelqu'un a modifié cette photo avec une version plus récente de Lumenark. Mettez à jour Lumenark pour la voir. Jusque-là, vos modifications restent sur cet ordinateur.
library-error-bring-edits-back = Impossible de ramener les modifications : { $technical-details }
library-status-edits-back = Les modifications sont revenues. Vous pouvez les annuler dans l'historique
library-shared-limits-view = Vous pouvez uniquement voir cette photo d'un projet partagé. Pour la modifier, créez une copie virtuelle, que les autres ne voient pas, ou demandez la permission au propriétaire du projet.
library-shared-limits-comment = Vous pouvez commenter cette photo d'un projet partagé et l'évaluer. Pour la modifier, créez une copie virtuelle, que les autres ne voient pas, ou demandez la permission au propriétaire du projet.
library-note-for-others-delete =  Les autres avec le projet partagé sont prévenus, et les fichiers qu'ils ont reçus vont à leur corbeille.
library-note-for-others-keep =  Les autres avec un projet partagé sont prévenus, et leurs fichiers restent également.
library-error-retry-sync = Impossible de réessayer : { $technical-details }
library-sign-synced = Partagé, synchronisé
library-sign-busy = Partagé, synchronisation
library-sign-off = Partagé, hors ligne
library-sign-attention = Partagé, nécessite une attention
library-sign-ended = Vous n'avez plus accès à ce projet. Il reste sur cet ordinateur jusqu'à ce que vous le supprimiez
library-sign-conflict-one = Vous et quelqu'un d'autre avez modifié la même valeur. Cliquez pour décider
library-sign-conflicts = Vous et d'autres avez modifié les mêmes { $count } valeurs. Cliquez pour décider
library-sign-refused = { $count ->
    [one] Le Hub n'a pas accepté une modification
   *[other] Le Hub n'a pas accepté { $count } modifications
}
library-sign-too-new = Quelqu'un a modifié des photos avec une version plus récente de Lumenark. Mettez à jour pour les voir
library-sign-hub-off = Le Lumenark Hub est éteint, ou ce projet est sur un autre{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Une photo ou un dossier attend d'être envoyé" }
   *[many] { ". " }{ $waiting } photos ou dossiers attendent d'être envoyés
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Une photo ou un dossier attend d'être envoyé" }
   *[many] { ". " }{ $waiting } photos ou dossiers attendent d'être envoyés
}
library-sign-waiting-files = Partagé. En attente des fichiers de { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} depuis un autre ordinateur
library-sign-synced-time = Partagé. Tout est synchronisé{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", dernière fois à " }{ $time }
}
library-sign-syncing = Partagé. Synchronisation{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Une photo ou un dossier attend d'être envoyé" }
   *[many] { ". " }{ $waiting } photos ou dossiers attendent d'être envoyés
}

# Library awaited-photo previews.
library-awaited-video-short = Pas sur cet ordinateur
library-awaited-video-long = Cette vidéo est sur un autre ordinateur. Seuls les aperçus de photos sont partagés dans ce projet
library-awaited-no-file-short = Fichier pas encore ici
library-awaited-no-file-long = Le fichier est sur un autre ordinateur. Il arrive quand Lumenark y est ouvert
library-awaited-outdated-short = En attente d'un nouvel aperçu
library-awaited-outdated-long = Quelqu'un a modifié cette photo après la création de l'aperçu. Un nouveau arrive quand Lumenark est ouvert sur un ordinateur avec l'original
library-awaited-preview-short = Aperçu
library-awaited-preview-original-long = L'original est en route. Vous pourrez modifier la photo quand il sera là
library-awaited-preview-only-long = Seuls les aperçus sont partagés dans ce projet. Vous pouvez évaluer et décrire la photo, mais pas la modifier

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Le vôtre
    [edit] Vous pouvez modifier
    [comment-and-rate] Vous pouvez commenter et évaluer
   *[view] Vous pouvez voir
}
library-connect-hub = Connectez-vous d'abord au Hub, dans Paramètres sur la page Collaboration
library-connect-hub-page = Connectez-vous d'abord au Hub, dans Paramètres sur la page Collaboration.
library-shared-projects-title = Projets partagés
library-shared-on-this-computer = Sur cet ordinateur
library-shared-none-can-share = Aucun. Pour partager un projet, choisissez « Partager… » dans son menu.
library-shared-none-cannot-share = Aucun. Pour participer à un projet, entrez le code d'une invitation.
library-waiting-for-hub = En attente du Hub…
library-shared-too-large = { $count ->
    [one] { $count } photo ne peut pas être envoyée
   *[other] { $count } photos ne peuvent pas être envoyées
}, car le Hub n'accepte pas les fichiers de cette taille
library-shared-show-photos = Afficher les photos
library-shared-decide = Décider…
library-shared-delete-received = Supprimer les fichiers reçus…
library-shared-keep-normal = Conserver comme projet normal…
library-shared-keep-only-here = Conserver uniquement ici
library-shared-keep-only-here-hint = Ne pas envoyer les modifications que le Hub n'a pas acceptées. Les autres ne les voient pas
library-shared-only-in-hub = Uniquement dans le Hub
library-shared-none-other = Aucun. Les projets que vous partagez ou rejoignez sur un autre ordinateur apparaissent ici.
library-shared-add-to-computer = Ajouter à cet ordinateur
library-shared-join-with-code = Rejoindre avec un code
library-shared-code-hint = Code d'une invitation
library-shared-join = Rejoindre
library-share-question = Partager « { $name } » ?
library-share-question-text = { $count ->
    [one] { $count } photo avec
   *[other] { $count } photos avec
} leurs modifications, évaluations, mots-clés, descriptions, emplacements et commentaires sont envoyés à { $server }, et les changements ultérieurs également. Quiconque gère ce Hub peut les voir.
library-share-send-originals = Envoyer les fichiers originaux
library-share-originals-hint = Les autres peuvent modifier les photos et voir toutes les modifications immédiatement.
library-share-previews-hint = Les autres ne reçoivent que des images plus petites, qu'ils peuvent évaluer et décrire.
library-share-files-hint = Les fichiers sont envoyés pendant que Lumenark est ouvert sur cet ordinateur.
action-share = Partager
library-stop-sharing-question = Arrêter le partage ?
library-stop-sharing-text = Il devient un projet normal sur cet ordinateur, avec toutes les photos et modifications. Les changements pas encore envoyés restent ici uniquement.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Les originaux de { $without ->
        [one] { $without } photo ne sont pas
       *[other] { $without } photos ne sont pas
    } sur cet ordinateur. Ils n'arriveront plus, et il n'y aura plus d'aperçu d'eux après cela.
}
library-stop-sharing-accept = Arrêter le partage
library-stop-for-everybody = Pour tout le monde
library-stop-for-everybody-hint = Les autres conservent ce qu'ils ont, mais ne reçoivent plus de changements.
library-leave-question = Quitter le projet ?
library-leave-text = Vous ne recevez plus de changements, sur aucun de vos ordinateurs. Le propriétaire peut vous inviter à nouveau. Vos changements pas encore envoyés restent ici uniquement.
action-leave = Quitter
library-leave-delete-received = Supprimer ce que j'ai reçu
library-leave-delete-hint = Les fichiers des autres vont à la corbeille, et leurs photos et vos modifications de celles-ci sont retirées de la bibliothèque. Vous ne pouvez pas annuler cela dans Lumenark. Les photos que vous avez ajoutées restent.
library-leave-keep-hint = Il devient un projet normal sur cet ordinateur, avec toutes les photos et modifications.
library-delete-received-question = Supprimer les fichiers reçus ?
library-delete-received-text = Les fichiers de { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} des autres vont à la corbeille. Les photos et vos modifications de celles-ci sont retirées de la bibliothèque. Vous ne pouvez pas annuler cela dans Lumenark. Les photos que vous avez ajoutées restent.
library-keep-normal-question = Le conserver comme projet normal ?
library-keep-normal-text = Toutes les photos et modifications restent. Il n'est plus connecté au projet partagé.
action-keep = Conserver
library-status-project-shared = « { $name } » est partagé
library-error-share-project = Impossible de partager le projet : { $technical-details }
library-status-project-not-shared = Le projet n'est plus partagé sur cet ordinateur
library-error-stop-sharing = Impossible d'arrêter le partage : { $technical-details }
library-status-project-already-here = Ce projet est déjà sur cet ordinateur
library-status-receiving-project = Réception de « { $name } »
library-error-add-project = Impossible d'ajouter le projet : { $technical-details }
library-error-leave-project = Impossible de quitter le projet : { $technical-details }
library-status-moving-received-files = Déplacement des fichiers reçus vers la corbeille…
library-error-delete-received-files = Impossible de supprimer les fichiers reçus : { $technical-details }
library-status-removed-others = { $count ->
    [one] { $count } photo des autres retirée
   *[other] { $count } photos des autres retirées
} de cet ordinateur
library-status-changes-stay-here = Ces modifications restent uniquement sur cet ordinateur
library-error-keep-changes = Impossible de conserver les modifications : { $technical-details }
library-error-store-project-settings = Impossible d'enregistrer les paramètres du projet : { $technical-details }
library-member-rights = { $rights ->
    [view] Voir
    [comment-and-rate] Commenter et évaluer
    [edit] Modifier
   *[owner] Propriétaire
}
library-member-rights-hint = { $rights ->
    [view] Ils voient les photos avec toutes les modifications et reçoivent les fichiers.
    [comment-and-rate] Ils peuvent aussi écrire des commentaires, donner des étoiles et définir des étiquettes de couleur.
   *[edit] Ils peuvent tout modifier, et aussi ajouter et retirer des photos.
}
library-members-owner-only = Seul le propriétaire du projet peut inviter et retirer des personnes.
library-members-delete-files = Supprimer les fichiers pour tout le monde
library-members-delete-files-hint = Si quelqu'un retire une photo du projet, le fichier que les autres ont reçu va à leur corbeille. Les fichiers qu'ils ont ajoutés eux-mêmes restent toujours, ainsi que les photos avec des changements pas encore envoyés. Sans cela, les fichiers reçus ne sont jamais supprimés.
library-members-header = Membres
action-refresh = Actualiser
library-members-nobody = Personne d'autre n'a accès.
library-members-since = depuis { $date }
library-members-remove = Retirer…
library-members-invite = Inviter quelqu'un
library-members-no-permissions = Cette version du Hub n'a pas de permissions, donc tout le monde que vous invitez peut tout modifier. Mettez à jour le Hub pour choisir ce qu'ils peuvent faire.
library-members-they-can = Ils peuvent
library-members-create-code = Créer un code
library-members-invitation-text = Pour une personne, avec la permission « { $rights } ». Il fonctionne encore { $minutes } minutes.
library-members-invitation-hint = Ils ont aussi besoin de l'adresse du Hub. Ils entrent les deux dans Paramètres, sur la page Collaboration, ou uniquement le code dans « Projets partagés » s'ils utilisent déjà ce Hub.
library-members-title = Personnes dans « { $name } »
library-members-remove-question = Retirer { $name } du projet ?
library-members-remove-text = Ils ne reçoivent plus de changements, sur aucun de leurs ordinateurs. Les fichiers et modifications qu'ils ont déjà reçus restent chez eux, et personne ne peut les reprendre.
library-conflict-field = { $field ->
    [edits] Modifications
    [rating] Évaluation
    [color] Étiquette de couleur
    [flag] Drapeau
    [title] Titre
    [caption] Légende
    [creator] Créateur
    [copyright] Copyright
    [location] Emplacement
    [capture-time] Date de capture
    [custom] Champ personnalisé
    [name] Nom
   *[value] Valeur
}
library-conflict-value-none = Aucune
library-conflict-value-rating = { $value } sur 5 étoiles
library-conflict-value-rejected = Rejetée
library-conflict-value-picked = Sélectionnée
library-conflict-value-removed = Retirée
library-conflicts-title = Modifié par vous et d'autres
library-conflicts-text = Vous et quelqu'un d'autre avez modifié ces valeurs en même temps. Vos photos conservent vos valeurs jusqu'à ce que vous décidiez, et les autres conservent les leurs.
library-conflicts-keep-mine = Tout conserver de moi…
library-conflicts-use-theirs = Tout utiliser des autres…
library-conflicts-field-of = { $field } de { $name }
library-conflicts-you = Vous
library-conflicts-keep-mine-button = Conserver les miennes
library-conflicts-use-theirs-button = Utiliser les leurs
library-conflicts-use-all-question = Utiliser { $count } valeurs des autres ?
library-conflicts-keep-all-question = Conserver { $count } de vos valeurs ?
library-conflicts-use-all-text = Les vôtres sont remplacées. Vos modifications restent dans l'historique des photos, mais vos évaluations, étiquettes et descriptions ne peuvent pas être ramenées.
library-conflicts-keep-all-text = Elles remplacent celles des autres sur tous les ordinateurs. Les modifications restent dans l'historique des photos.
library-conflicts-use-for-all = Utiliser pour tout
library-error-read-conflicts = Impossible de lire ce que vous devez décider : { $technical-details }
library-error-store-decision = Impossible d'enregistrer votre décision : { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Importation non démarrée
    [running] Importation en cours
    [interrupted] Importation interrompue
    [failed] Importation échouée
    [cancelled] Importation arrêtée
   *[completed] Importation terminée
} : { $added } ajouté(s){ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG combiné(s) avec RAW
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } déjà dans la bibliothèque
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } retrouvé(s)
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } remplacé(s)
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } avec un fichier annexe XMP
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } dans d'autres formats ignoré(s)
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } échec
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } non retiré(s) de la source
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } avec mappages de développement étrangers
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } restant(s)
}

import-report-title = Rapport d'importation

import-report-not-imported = Non importé

import-report-not-removed = Importé, mais toujours sur l'appareil photo ou la carte

import-report-failed-sidecars = Importé sans son fichier annexe XMP

import-report-comment-issues = Importé sans commentaires (les métadonnées standard ont été conservées)

import-report-foreign-edits-title = Modifications d'autres applications trouvées

import-report-foreign-edits-description = Les champs globaux pris en charge sont importés lorsque possible. Le XMP étranger reste dans les fichiers.

import-report-foreign-edit-count = { $name } : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}

import-report-develop-title = Compatibilité de développement étrangère

import-report-develop-summary = { $image } — { $source } (mappage v{ $mapping-version }, processus { $process-kind ->
    [version] { $process }
    [assumed-2012] Processus 2012 supposé
   *[unknown] inconnu
})

import-report-develop-counts = { $mapped } mappé(s), { $changed } modifié(s) ; { $applied ->
    [applied] appliqué(s)
   *[not-applied] non appliqué(s)
}

status-importing-photos = Importation des photos…

status-import-stopping = Arrêt…

import-action-stop = Arrêter l'importation
import-stop-question = Arrêter cette importation ?
import-stop-text = { $done } fichiers sur { $total } sont terminés. Les photos déjà importées restent dans la bibliothèque, et vous pouvez continuer avec les autres plus tard. L'importation continue jusqu'à ce que vous décidiez.
import-stop-decline = Continuer l'importation

import-progress = { $done } sur { $total }

import-job-problem = { $state ->
    [pending] Importation non démarrée
    [running] Importation en cours
    [interrupted] Importation interrompue
    [failed] Importation échouée
    [cancelled] Importation arrêtée
   *[completed] Importation terminée
} : { $technical-details }

error-import-not-finished = L'importation n'est pas terminée : { $technical-details }

error-import-history-read = Impossible de lire les dernières importations : { $technical-details }

error-import-history = Impossible de mettre à jour l'historique d'importation : { $technical-details }

import-interrupted = Une importation a été interrompue

import-left-to-import = { $count ->
    [one] { $count } photo restant à importer
   *[other] { $count } photos restant à importer
}

import-action-show = Afficher

import-action-continue = Continuer

import-action-continue-import = Continuer l'importation

import-continue-hint = Importer le reste avec les mêmes choix

import-interrupted-count = { $count ->
    [one] { $count } importation a été interrompue
   *[other] { $count } importations ont été interrompues
}

import-history-title = Historique d'importation

import-history-preserved = Les photos restent dans la bibliothèque si vous retirez une importation de cette liste.

import-history-empty = Pas encore d'importations

import-history-running = Importation en cours. La barre d'état affiche la progression

import-history-unreadable = Ceux-ci ne peuvent pas être lus

import-action-retry-failed = Réessayer les fichiers en échec

import-retry-hint = Importer à nouveau les fichiers en échec, par exemple après avoir libéré de l'espace sur le disque

import-action-show-report = Afficher le rapport

import-report-hint = Lister les fichiers avec des problèmes

import-action-remove = Retirer

import-remove-hint = Oublier cette importation. Les photos restent dans la bibliothèque

import-wait-finished = Attendez que l'importation en cours soit terminée

import-none = Aucun

import-button = Importer { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } photo
   *[other] { $photos } photos
}
    [videos] { $videos ->
    [one] { $videos } vidéo
   *[other] { $videos } vidéos
}
   *[both] { $photos ->
    [one] { $photos } photo
   *[other] { $photos } photos
} et { $videos ->
    [one] { $videos } vidéo
   *[other] { $videos } vidéos
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }ignorer { $skipped }
}

import-folder-in-library = Dossier dans la bibliothèque

import-create-folder-inside = Créer un nouveau dossier dedans

import-create-folder = Créer un nouveau dossier

import-folder-name-hint = Nom du dossier

import-missing-select-photos = Sélectionnez d'abord les photos à importer

import-missing-destination = Choisissez d'abord le dossier pour les photos

import-missing-folder-name = Entrez d'abord un nom pour le nouveau dossier

import-from = De

import-folder-with-photos = Dossier avec des photos

import-memory-card = Carte mémoire : { $name }

import-camera = Appareil photo : { $name }

import-looking-for-devices = Recherche d'appareils photo et de cartes mémoire…

import-no-devices = Aucun appareil photo ou carte mémoire n'est connecté.

import-search-again = Rechercher à nouveau

import-include-subfolders = Inclure les sous-dossiers

import-create-source-folders = Créer les dossiers de la source

import-only-new-photos = Uniquement les nouvelles photos

import-only-show-new-photos = Afficher uniquement les nouvelles photos

import-all-formats = Tous les formats

import-select-all = Tout sélectionner

import-select-none = Tout désélectionner

import-photo-size-hint = Taille des photos

import-compare-library = Comparer { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} avec la bibliothèque…

import-compare-library-hint = La bibliothèque a peut-être déjà ces photos. Choisissez de les ignorer, de remplacer la photo dans la bibliothèque ou de conserver les deux

import-filter-shown = { $shown } sur { $all } affichées, { $selected } sélectionnées

import-comparing-library = Comparaison avec la bibliothèque : { $checked } sur { $all }

import-looking-similar = Recherche de photos similaires : { $count } restant(es)

import-library-not-compared = { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} de la bibliothèque pas encore comparée(s)

import-unsupported-count = Dans d'autres formats : { $count }

import-exports-left-out = Dossiers avec exportations, non affichés : { $count }

import-exports-left-out-hint = Les exportations de projets ne sont pas des photos à importer. Choisissez un tel dossier lui-même pour les importer.

import-unreadable-folders = Dossiers qui n'ont pas pu être lus : { $count }

import-not-read = Non lu

import-looking-for-photos = Recherche de photos…

import-choose-source = Choisissez un appareil photo ou un dossier avec des photos.

import-no-photos = Il n'y a pas de photos ici.

import-no-filter-match = Aucune photo ne correspond au filtre.

import-compare-with-library = Comparer avec la bibliothèque

import-compare-with-similar-new = Comparer avec des nouvelles photos similaires

import-compare-with-similar-new-ellipsis = Comparer avec des nouvelles photos similaires…

import-compare-with-library-ellipsis = Comparer avec la bibliothèque…

import-choose = Choisir…

import-combine-raw-jpeg = Combiner RAW et JPEG

import-combine-raw-jpeg-hint = Un fichier RAW et un fichier JPEG ou HEIC avec le même nom dans le même dossier deviennent une seule photo. Lumenark modifie le fichier RAW et conserve l'autre avec

import-include-videos = Inclure les vidéos

import-include-videos-hint = Les vidéos reçoivent des évaluations, mots-clés et dossiers comme les photos. Elles s'ouvrent dans le lecteur par défaut du système

import-look-for-similar = Rechercher des photos similaires

import-look-for-similar-hint = Compare l'apparence des nouvelles photos avec celles de la bibliothèque, par exemple pour trouver des copies plus petites. Lit chaque photo complètement, donc prend plus de temps. Les photos similaires sont importées sauf si vous décidez autrement

import-similar-library-hint = Les photos similaires ne sont trouvées que si la bibliothèque a été comparée avant. Utilisez « Rechercher des photos similaires… » dans la Bibliothèque pour cela

import-similar-disabled-camera = Pas pour les appareils photo, car leurs aperçus sont trop petits

import-leave-files = Les laisser où ils sont

import-camera-copy-disabled-hint = Les photos sur un appareil photo ou une carte mémoire doivent être copiées, car il ne sera pas toujours connecté

import-copy-to-folder = Les copier vers un dossier

import-source-stays = La source reste telle quelle

import-move-to-folder = Les déplacer vers un dossier

import-move-hint = Chaque photo est supprimée de la source après vérification de sa copie

import-destination-folder = Dossier pour les photos

import-by-date = Utiliser des sous-dossiers pour l'année, le mois et le jour

import-back-to-library-hint = Retour à la bibliothèque (Échap)

import-folder-missing = Ce dossier n'existe pas : { $path }

import-project-folder = Dans le dossier sur disque du projet

import-project-folder-hint = Suggéré car les photos sont pour ce projet. Les fichiers déjà dans son dossier restent où ils sont. Un autre choix ne compte que cette fois.

import-new-photos = Nouvelles photos

import-preset = Préréglage

import-edits = Modifications

import-keywords = Mots-clés

import-keywords-example-hint = Client X, Lieux/Italie

import-keywords-separator-hint = Séparés par des virgules. Un / place un mot-clé dans un autre

import-metadata = Métadonnées

import-template-deleted = Un modèle qui a été supprimé

import-custom-template-hint = Remplit les champs personnalisés pour lesquels les photos n'ont pas de valeur

import-same-as-previous = Comme la photo précédente

import-previous-edits-hint = Ses réglages, sans calques, réparations et recadrage

import-no-develop-presets = Enregistrez des préréglages dans Développement pour les choisir ici

import-only-watched-folder = Uniquement pour un dossier surveillé

import-delete = Supprimer

import-delete-preset-hint = La bibliothèque ne change pas

import-save-ellipsis = Enregistrer…

import-save-preset-hint = Enregistrer les choix ci-dessous pour les réutiliser

import-preset-name-hint = Nom du préréglage

import-action-save = Enregistrer

import-action-replace = Remplacer

import-save-presets-error = Impossible d'enregistrer les préréglages : { $technical-details }

import-edits-as-imported = Tel qu'importé

import-edits-from-library = Ceux de la photo dans la bibliothèque

import-choice-name = { $choice ->
    [skip] Ignorer
    [replace] Remplacer
    [keep-both] Conserver les deux
   *[undecided] Indécis
}

import-choice-description = { $choice ->
    [skip] Conserver uniquement la photo dans la bibliothèque
    [replace] Utiliser le nouveau fichier, avec les modifications et l'évaluation de la bibliothèque
   *[keep-both] Importer le nouveau fichier comme une autre photo
}

import-badge = { $kind ->
    [replaces] Remplace
    [keep-both] Conserver les deux
    [keep] Conserver
    [in-library] Dans la bibliothèque
    [same-shot] Même prise dans la bibliothèque
    [similar-in-library] Similaire dans la bibliothèque
    [similar-new] Nouvelle photo similaire
    [sharpest] Plus nette
    [stays] Reste
   *[similar] Similaire
}

import-review-title = { $side ->
    [new-file] Nouveau fichier
    [in-library] Dans la bibliothèque
    [stays] Reste
   *[similar] Similaire
}

import-facts-label = { $field ->
    [name] Nom
    [pixels] Pixels
    [file-size] Taille du fichier
    [taken] Prise le
    [folder] Dossier
   *[edits] Modifications
}

import-edits-text = { $state ->
    [edited] Modifiée
   *[not-edited] Non modifiée
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }copie virtuelle { $variant }
}

import-loading = Chargement…

import-only-small-preview = Uniquement le petit aperçu, jusqu'à son importation

import-all-photos = Toutes les photos

import-back-to-all-photos-hint = Retour à toutes les photos (Échap)

import-previous-photo-hint = Photo précédente (flèche gauche)

import-next-photo-hint = Photo suivante (flèche droite)

import-review-similar-look = Semble similaire. Cela peut être une copie ou une autre photo du même sujet

import-review-same-shot = Même nom et heure, mais un autre fichier

import-review-camera-same = Même nom, taille et heure

import-review-identical = Les fichiers sont identiques

import-copy-number = Copie { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Touche { $number }
    [replace] Le fichier précédent n'est pas supprimé. Les copies virtuelles utilisent également le nouveau fichier. Touche { $number }
   *[keep-both] La photo dans la bibliothèque ne change pas. Touche { $number }
}

import-choice-disabled-hint = La bibliothèque a ce fichier comme JPEG d'une photo RAW, ou un seul des deux est un fichier RAW. Les mêmes modifications ne conviendraient pas

import-use-choice-for-all = Utiliser « { $choice ->
    [skip] Ignorer
    [replace] Remplacer
   *[keep-both] Conserver les deux
} » pour toutes les { $count } photos { $kind ->
    [identical] identiques
   *[matching] correspondantes
}

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Ignorer : { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Remplacer : { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Conserver les deux : { $keep-both }
}

import-watch-folder-with-new-photos = Dossier avec de nouvelles photos

import-watch-combine-hint = Le fichier RAW et le fichier JPEG d'une prise deviennent une seule photo

import-watch-show-each-large = Afficher chaque nouvelle photo en grand

import-watch-description = Les nouvelles photos dans ce dossier sont importées immédiatement. Choisissez le dossier où le logiciel de votre appareil photo enregistre ses photos.

import-watch-folder-to-watch = Dossier à surveiller

import-watch-import-existing = Importer les photos qui y sont déjà

import-watch-missing-folder = Choisissez d'abord le dossier à surveiller

import-watch-title = Surveiller un dossier

import-watch-start = Commencer la surveillance

import-watching = Surveillance de { $folder }

import-watching-without-exports = Surveillance de { $folder }, sans les exportations de projets

import-watch-session-ended = La session est terminée : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} ajoutée(s)

import-watch-stopped = Surveillance du dossier arrêtée : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} ajoutée(s)

import-watch-internal-error = Surveillance du dossier arrêtée : il y a eu une erreur interne

import-watch-new-photos = Nouvelles photos : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}

import-watch-stop = Arrêter la surveillance

import-watch-show-new-photos = Afficher les nouvelles photos

import-watch-show-new-photos-hint = Afficher chaque nouvelle photo en grand pendant que la Bibliothèque est ouverte

import-watch-not-imported = { $count } non importé(s)

import-watch-retry-hint = Réessayé automatiquement

import-watch-unavailable = Dossier surveillé non disponible

import-watch-session-count = { $name } : { $count } nouveau(x)

import-watch-folder-count = Surveillance de { $name } : { $count } nouveau(x)

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Dossier pour toutes les sessions
import-tether-subfolders = { $subfolders ->
    [none] Pas de sous-dossiers
    [by-hour] Un sous-dossier pour chaque heure
   *[by-shot-number] Un sous-dossier pour chaque 100 prises
}
import-tether-missing-library = Installez d'abord libgphoto2
import-tether-missing-session-name = Entrez d'abord un nom pour la session
import-tether-missing-folder = Choisissez d'abord où enregistrer les photos
import-tether-install-macos = Installez-le avec Homebrew : brew install libgphoto2
import-tether-install-linux = Installez le paquet libgphoto2 (Fedora) ou libgphoto2-6 (Debian et Ubuntu)
import-tether-library-missing = Le contrôle des appareils photo nécessite la bibliothèque libre libgphoto2, qui n'a pas été trouvée.
import-tether-error-library-missing = libgphoto2 n'est pas installé : { $technical-details }
import-tether-error-in-use = Un autre programme utilise l'appareil photo. Fermez les programmes qui affichent ses photos
import-tether-error-disconnected = La connexion à l'appareil photo a été perdue
import-tether-error-busy = L'appareil photo est occupé
import-tether-error-not-supported = L'appareil photo ne prend pas cela en charge
import-tether-check-again = Vérifier à nouveau
import-tether-watch-works = « Surveiller un dossier… » fonctionne sans cela.
import-tether-description = Les photos d'une session sont enregistrées dans leur propre dossier et importées.
import-tether-session-label = Session
import-tether-session-name-hint = Nom de la session
import-tether-save-folder-in = Enregistrer son dossier dans
import-tether-session-exists = Cette session existe déjà et est continuée.
import-tether-session-title = Session tethered
import-tether-start-session = Démarrer la session
import-tether-next-photos-title = Prochaines photos
import-tether-next-photos-description = Ce que les prochaines photos de cette session reçoivent lors de leur importation.
import-tether-use-for-next = Utiliser pour les prochaines photos
import-tether-setting-name = { $kind ->
    [shutter-speed] Vitesse d'obturation
    [aperture] Ouverture
    [iso] ISO
    [exposure-compensation] Compensation d'exposition
    [white-balance] Balance des blancs
    [focus-mode] Mode de mise au point
   *[storage] Enregistrer les photos sur
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] BB
    [focus-mode] MAP
   *[storage] Enregistrer sur
}
import-tether-setting-fixed-hint = { $name }, choisi par l'appareil photo
import-tether-storage-choice = { $storage ->
    [internal-ram] Cet ordinateur uniquement
   *[memory-card] Également la carte mémoire
}
import-tether-capturing = Capture…
import-tether-capture = Capturer
import-tether-take-photo = Prendre une photo
import-tether-firmware = Micrologiciel { $version }
import-tether-firmware-unknown = Micrologiciel inconnu
import-tether-live-view = Vue en direct
import-tether-connecting = Connexion…
import-tether-disconnect = Déconnecter
import-tether-session-ellipsis = Session tethered…
import-tether-button-hint = Contrôler un appareil photo connecté par USB et importer ses photos immédiatement
import-tether-session-started = « { $name } » démarrée
import-tether-camera-lost = { $model } : { $technical-details }
import-tether-saving = Enregistrement des dernières photos…
import-tether-connect-hint = Connectez un appareil photo avec un câble USB et allumez-le.
import-tether-connect-camera = Connecter { $model }
import-tether-next-photos-hint = Choisissez les modifications et mots-clés que les prochaines photos reçoivent
import-tether-next-photos-ellipsis = Prochaines photos…
import-tether-end-session = Terminer la session
import-tether-live-view-of = Vue en direct de { $model }
import-tether-close-live-view = Fermer la vue en direct

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Empiler les photos similaires
import-stacks-toggle-hint = Afficher les nouvelles photos qui se ressemblent comme une seule. Elles sont toutes importées sauf si vous décidez autrement
import-groups-decided = { $groups ->
    [one] { $groups } groupe, { $decided } décidé(s)
   *[other] { $groups } groupes, { $decided } décidé(s)
}
import-groups-review = Examiner les groupes…
import-groups-review-hint = Comparer les nouvelles photos similaires côte à côte et choisir celles à importer
# Short labels on a small photo.
import-stack-identical = Fichiers identiques
import-stack-burst = Rafale · { $seconds } s
import-stack-same-time = Même heure
import-stack-similar = Similaire
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } fichier identique
   *[other] { $count } fichiers identiques
}
import-stack-title-burst = { $count ->
    [one] Rafale · { $count } photo en { $seconds } s
   *[other] Rafale · { $count } photos en { $seconds } s
}
import-stack-title-same-time = { $count ->
    [one] { $count } photo similaire à la même heure
   *[other] { $count } photos similaires à la même heure
}
import-stack-title-similar = { $count ->
    [one] { $count } photo similaire
   *[other] { $count } photos similaires
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } sur { $count }
import-stack-library = { $count } similaire(s) dans la bibliothèque
import-stack-open-hint = Cliquez pour toutes les afficher
import-stack-close-hint = Cliquez pour les masquer à nouveau
import-stack-compare = Comparer…
import-stack-compare-hint = Comparer ces photos côte à côte (barre d'espace)
import-stack-keep-all = Tout conserver
import-stack-keep-all-hint = Tout importer, y compris les fichiers identiques, et ne plus les trouver ensemble
import-stack-collapse = Réduire
import-stack-collapse-hint = Les afficher à nouveau comme une pile (Échap)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Meilleure jusqu'ici
import-group-number = Groupe { $number } sur { $total }
import-group-counts = { $kept } conservée(s) · { $skipped } ignorée(s) · { $undecided } indécise(s)
import-group-previous-hint = Groupe précédent (flèche haut)
import-group-next-hint = Groupe suivant (flèche bas)
import-group-skip = Ignorer
import-group-skip-text = Ne pas importer la photo de droite
import-group-skip-hint = Le fichier reste où il est
import-group-keep = Conserver
import-group-keep-text = Importer les deux et ne plus les trouver ensemble
import-group-keep-hint = Les photos sans décision sont également importées, mais la Bibliothèque les retrouve
import-group-better = Meilleure
import-group-better-text = Comparer les autres avec la photo de droite
import-group-better-hint = Elle devient la meilleure photo jusqu'ici. Vous déciderez de la précédente plus tard
import-group-undecided = Indécise
import-group-skip-rest = Ignorer le reste
import-group-skip-rest-hint = Importer uniquement la meilleure photo de ce groupe et celles que vous avez conservées
import-group-keep-rest = Conserver le reste
import-group-keep-rest-hint = Conserver toutes les photos de ce groupe sur lesquelles vous ne vous êtes pas décidé
import-group-undo = Annuler
import-group-undo-hint = Reprendre la dernière décision (Ctrl+Z, ou Cmd+Z sur Mac)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Plus nette
import-sharpest-hint = Nettement plus nette que les autres photos de ce groupe. Vérifiez les visages vous-même, car un arrière-plan net compte aussi
import-group-identical-hint = Un seul de ces fichiers est importé sauf si vous en conservez plus
import-groups-all-decided = Vous vous êtes décidé sur tous les groupes

# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Styles
develop-tab-light = Lumière
develop-tab-color = Couleur
develop-tab-detail = Détail
develop-tab-mask = Masque
develop-tab-lens = Objectif
develop-tab-crop = Recadrage
develop-tab-history = Historique
develop-tab-looks-help = Profil d'appareil photo, styles et préréglages
develop-tab-light-help = Exposition, contraste et courbes
develop-tab-color-help = Balance des blancs, saturation, noir et blanc, couleurs individuelles et étalonnage
develop-tab-detail-help = Accentuation, réduction du bruit, lissage de peau, vignettage et grain
develop-tab-mask-help = Opacité, mode de fusion et zone du calque sélectionné
develop-tab-lens-help = Corriger la distortion, les franges de couleur et les coins sombres
develop-tab-crop-help = Recadrer, redresser, corriger la perspective, tourner ou retourner la photo
develop-tab-history-photo-help = Instantanés, étapes de modification et infos de la photo

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Info
develop-info-file = Fichier
develop-info-format = Format
develop-info-size = Taille
develop-info-cropped = Recadrée
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Hautes lumières jusqu'à { $stops } IL au-dessus du blanc
develop-info-taken = Prise le
develop-info-camera = Appareil photo
develop-info-lens = Objectif
develop-info-focal-length = Distance focale
develop-info-aperture = Ouverture
develop-info-iso = ISO
develop-info-shutter = Obturation
develop-info-location = Emplacement
develop-info-focus-area = Zone de mise au point
develop-info-focus-distance = Distance de mise au point

# Develop history panel chrome.
develop-history-snapshot-name-hint = Nom de l'instantané
develop-history-new-snapshot = Nouvel instantané
develop-history-rename-snapshot = Renommer l'instantané
develop-history-snapshots-section = Instantanés
develop-history-steps-section = Étapes

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Non modifiée
develop-history-first-edits = Premières modifications
develop-history-back = Retour à une étape antérieure
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } changement
   *[other] { $count } changements
}
develop-history-author = { $author } : { $step }
develop-history-part-camera-profile = Profil d'appareil photo
develop-history-part-ai-noise-removal = Réduction du bruit IA
develop-history-part-repair = Réparation
develop-history-part-lens-correction = Correction d'objectif
develop-history-part-crop = Recadrage
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Réduction du bruit
    [skin] Peau
    [white-balance] Balance des blancs
    [light] Lumière
    [curves] Courbes
    [mixer] Mixeur de couleurs
    [black-white] Noir et blanc
    [color] Couleur
    [grading] Étalonnage
    [sharpening] Accentuation
    [vignette] Vignettage
   *[grain] Grain
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Exposition
    [brightness] Luminosité
    [contrast] Contraste
    [highlights] Hautes lumières
    [shadows] Ombres
    [whites] Blancs
   *[blacks] Noirs
}
# { $name } is the raw look name.
develop-history-part-look = Style « { $name } »
develop-history-part-no-look = Pas de style
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Ajouter « { $name } »
develop-history-part-layer-added-count = { $count ->
    [one] Ajouter { $count } calque
   *[other] Ajouter { $count } calques
}
develop-history-part-layer-removed-one = Supprimer « { $name } »
develop-history-part-layer-removed-count = { $count ->
    [one] Supprimer { $count } calque
   *[other] Supprimer { $count } calques
}
develop-history-part-layers-changed = Calques
develop-history-part-layer-one = Calque « { $name } »
develop-history-part-layer-order = Ordre des calques

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Calques
develop-variant-original = Original
develop-variant-copy = Copie { $number }
develop-variant-new-copy = Nouvelle copie virtuelle
develop-variant-new-copy-hint = Modifier la même photo d'une autre manière. Le fichier n'est pas copié
develop-status-variant-created = Copie virtuelle { $number } créée
develop-error-variant-create = Impossible de créer une copie virtuelle : { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Affiché : Original
   *[copy] Affiché : Copie { $number }
}
develop-error-variant-open = Impossible d'ouvrir la copie : { $technical-details }
develop-error-histogram = Impossible de calculer l'histogramme : { $technical-details }
develop-no-photo-open = Aucune photo n'est ouverte
develop-background-title = Arrière-plan
develop-background-hint = Modifie toute la photo. Ajoutez un calque pour modifier une partie.
develop-dust-repair-count = { $count ->
    [one] { $count } réparation
   *[other] { $count } réparations
}
develop-error-preview-update = Impossible de mettre à jour l'aperçu : { $technical-details }
develop-error-preview-before-update = Impossible de mettre à jour l'avant-aperçu : { $technical-details }
develop-error-mask-edit = Impossible de modifier le masque : { $technical-details }
develop-status-no-mixer-color = Il n'y a pas de couleur à modifier. Cliquez sur quelque chose de moins gris
develop-error-mixer-color-pick = Impossible de choisir une couleur de mixeur : { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Rouge choisi dans le mixeur de couleurs
    [orange] Orange choisi dans le mixeur de couleurs
    [yellow] Jaune choisi dans le mixeur de couleurs
    [green] Vert choisi dans le mixeur de couleurs
    [aqua] Aqua choisi dans le mixeur de couleurs
    [blue] Bleu choisi dans le mixeur de couleurs
    [purple] Violet choisi dans le mixeur de couleurs
   *[magenta] Magenta choisi dans le mixeur de couleurs
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Cette photo a un aspect différent là où elle a été modifiée. Absent de cet ordinateur : { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Choisir le gris
develop-wb-pick-gray-hint = Cliquez sur quelque chose dans la photo qui devrait être gris
develop-wb-kelvin = Kelvin
develop-wb-presets = Préréglages :
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Lumière du jour
    [cloudy] Nuageux
    [shade] Ombre
    [tungsten] Tungstène
    [fluorescent] Fluorescent
    [flash] Flash
   *[other] { $name }
}
develop-wb-temperature = Température
develop-wb-tint = Teinte
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RVB
    [red] Rouge
    [green] Vert
   *[blue] Bleu
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Retirer le point
develop-curve-remove-point-hint = Cliquez sur la courbe pour ajouter ou sélectionner un point
develop-mixer-not-used-bw = Non utilisé en noir et blanc
develop-sharpening-amount = Quantité
develop-sharpening-radius = Rayon
develop-sharpening-threshold = Seuil
develop-sharpening-hint = Rayon : taille des détails. Seuil : laisse de côté le bruit et les zones lisses.
develop-noise-luminance = Luminance
develop-noise-keep-detail = Conserver les détails
develop-noise-color = Couleur
develop-skin-smoothness = Lissage
develop-skin-even-color = Couleur uniforme
develop-skin-keep-pores = Conserver les pores
develop-skin-size = Taille
develop-skin-hint = Pour un calque qui sélectionne la peau. Couleur uniforme : affaiblit les zones rouges. Taille : de la plus grande irrégularité dans la photo, environ la largeur d'un bouton.
develop-vignette-amount = Quantité
develop-vignette-midpoint = Point médian
develop-vignette-roundness = Roundness
develop-vignette-feather = Adoucissement
develop-vignette-hint = Point médian : distance du centre. Roundness : à gauche un rectangle, à droite un cercle. Adoucissement : la douceur du bord.
develop-grain-amount = Quantité
develop-grain-size = Taille
develop-grain-roughness = Rugosité
develop-grain-hint = Zoomez à 100 % pour le juger. Les petites images en montrent moins.
develop-color-vibrance = Vibrance
develop-color-saturation = Saturation
develop-slider-reset-hint = Double-cliquez pour réinitialiser

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Rouge
    [orange] Orange
    [yellow] Jaune
    [green] Vert
    [aqua] Aqua
    [blue] Bleu
    [purple] Violet
   *[magenta] Magenta
}
develop-pick-from-photo = Choisir dans la photo
develop-mixer-pick-hint = Cliquez sur une couleur dans la photo pour la choisir ici
develop-mixer-hue = Teinte
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Gauche : plus de { $before ->
    [red] rouge
    [orange] orange
    [yellow] jaune
    [green] vert
    [aqua] aqua
    [blue] bleu
    [purple] violet
   *[magenta] magenta
}. Droite : plus de { $after ->
    [red] rouge
    [orange] orange
    [yellow] jaune
    [green] vert
    [aqua] aqua
    [blue] bleu
    [purple] violet
   *[magenta] magenta
}.
develop-mixer-saturation = Saturation
develop-mixer-luminance = Luminance
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Ombres
    [midtones] Tons moyens
   *[highlights] Hautes lumières
}
develop-grading-wheel-hint = Glissez dans la roue pour ajouter une couleur. Double-clic pour la retirer
develop-grading-hue = Teinte
develop-grading-saturation = Saturation
develop-grading-luminance = Luminance
develop-grading-blending = Fusion
develop-grading-balance = Équilibre
develop-grading-hint = Fusion : à quel point les tons se chevauchent. Équilibre : à gauche compte plus de tons comme ombres, à droite comme hautes lumières.
develop-bw-remove-color = Retirer la couleur
develop-bw-remove-color-hint = L'étalonnage fonctionne toujours, par exemple pour le sépia
develop-bw-filter = Filtre
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Aucun
    [yellow] Jaune
    [orange] Orange
    [red] Rouge
    [green] Vert
    [blue] Bleu
   *[other] { $name }
}
develop-bw-filter-custom = Personnalisé
develop-bw-filter-hint = Comme un filtre coloré devant l'objectif

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Cliquez sur une couleur dans la photo pour y déplacer la plage
develop-hue-wheel-hint = Glissez la plage vers d'autres couleurs, ses côtés pour l'élargir et ses courbes pour choisir la saturation des couleurs.{ "\u000A" }Le gris est au milieu. Cliquez à l'extérieur pour y déplacer la plage
develop-hue-hue = Teinte
develop-hue-width = Largeur
develop-hue-least-saturated = Moins saturé
develop-hue-most-saturated = Plus saturé
develop-hue-smoothness = Douceur
develop-error-hue-pick = Impossible de choisir une couleur : { $technical-details }
develop-status-hue-gray = C'est du gris. Cliquez sur quelque chose avec une couleur

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Impossible de choisir la balance des blancs : { $technical-details }
develop-status-grey-too-dark = Trop sombre pour voir une couleur ici. Cliquez sur un gris plus clair
develop-status-grey-too-bright = Trop clair ici, donc sa couleur est perdue. Cliquez sur un gris plus sombre
develop-status-grey-out-of-range = Cette couleur est trop forte pour devenir grise. La balance des blancs est à sa limite
develop-status-grey-set = Balance des blancs définie
develop-grey-hint-too-dark = Trop sombre
develop-grey-hint-too-bright = Trop clair
develop-grey-hint-gray = Déjà gris
develop-grey-hint-colorful = Trop coloré
develop-grey-hint-click = Cliquez pour rendre gris

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Cliquez pour basculer entre couleurs et luminosité
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Cliquez pour basculer entre couleurs et luminosité{ "\u000A" }À droite de la ligne claire : hautes lumières plus claires que le blanc, jusqu'à { $stops ->
    [one] { $stops } IL
   *[other] { $stops } IL
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Ombres
   *[highlights] Hautes lumières
} { $percent }
develop-histogram-clipping-shadows-hint = Ombres : partie de la photo avec des détails perdus dans au moins un canal de couleur
develop-histogram-clipping-highlights-hint = Hautes lumières : partie de la photo avec des détails perdus dans au moins un canal de couleur
develop-histogram-clipping-highlights-hdr-hint = Hautes lumières : partie de la photo plus claire que cet écran ne peut afficher

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = Réduction du bruit IA
develop-denoise-toggle-hint = Pour les photos prises avec peu de lumière. Un réseau de neurones sur cet ordinateur supprime le bruit et conserve les détails. La photo n'est envoyée nulle part
develop-denoise-amount = Quantité
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Suppression du bruit… { $percent }%
develop-error-denoise = Impossible de supprimer le bruit : { $technical-details }
develop-status-denoise-fallback = Bruit supprimé sans la carte graphique, ce qui est plus lent ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Densité+ et densité-
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Densité+
   *[burn] Densité-
}
develop-dodge-burn-dodge-hint = Éclaircir des parties de la photo
develop-dodge-burn-burn-hint = Assombrir des parties de la photo
develop-dodge-burn-change-label = Changement
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Tous les tons
    [shadows] Ombres
    [midtones] Tons moyens
   *[highlights] Hautes lumières
}
develop-dodge-burn-tones-hint = Quelles parties réagissent, selon leur luminosité dans la photo non modifiée
develop-dodge-burn-hint = Repassez sur un endroit pour le renforcer. Alt en retire.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Nouveau profil à partir d'une charte couleur…
develop-chart-new-profile-hint = Créez un profil pour votre appareil photo à partir d'une photo d'une charte couleur à 24 patchs, comme la Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Aucune charte couleur n'a été trouvée. Déplacez les coins vers ses patchs
develop-error-chart-search = Impossible de rechercher une charte couleur : { $technical-details }
develop-chart-title = Profil à partir d'une charte couleur
develop-chart-searching = Recherche de la charte…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Différence de couleur moyenne dans cette photo : { $before } sans et { $after } avec le profil
develop-chart-difference-hint = Mesurée sur les 24 patchs avec la balance des blancs corrigée (CIEDE2000). Environ 1 est à peine visible
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ La balance des blancs de l'appareil photo ne correspond pas à cette lumière. Si vous la réglez dans l'appareil photo et reprenez les photos, la différence peut être { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ La charte n'est pas à cet endroit. Déplacez les coins vers ceux des 24 patchs couleur
    [too-bright] ⚠ Le patch blanc est trop clair pour être mesuré. Prenez la photo avec moins d'exposition
    [too-dark] ⚠ La charte est trop sombre. Prenez la photo avec plus d'exposition
    [unusable] ⚠ Aucun profil ne correspond à ces couleurs. Prenez la photo dans une lumière uniforme sans reflets
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Déplacez les coins vers ceux des 24 patchs couleur
develop-chart-name = Nom
develop-chart-set-wb = Définir la balance des blancs
develop-chart-set-wb-hint = Rend les patchs gris gris dans cette photo
develop-chart-set-exposure = Définir l'exposition
develop-chart-set-exposure-hint = Donne aux patchs gris la lumière qu'ils reflètent, 18 % pour le gris moyen
develop-chart-make-profile = Créer le profil
develop-chart-find-again = Rechercher à nouveau
# { $name } is the raw made-profile name.
develop-chart-profile-made = Profil « { $name } » créé. Vous pouvez le copier vers les autres photos dans cette lumière
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Impossible de créer le profil : La charte n'est pas à cet endroit. Déplacez les coins vers ceux des 24 patchs couleur
    [too-bright] Impossible de créer le profil : Le patch blanc est trop clair pour être mesuré. Prenez la photo avec moins d'exposition
    [too-dark] Impossible de créer le profil : La charte est trop sombre. Prenez la photo avec plus d'exposition
    [unusable] Impossible de créer le profil : Aucun profil ne correspond à ces couleurs. Prenez la photo dans une lumière uniforme sans reflets
   *[other] Impossible de créer le profil : { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Impossible de créer le profil : { $technical-details }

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
    [standard] Standard
    [neutral] Neutre
    [flat] Plat
    [linear] Linéaire
    [embedded] De la photo
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] Les couleurs et le contraste qui conviennent à l'appareil photo
    [neutral] Moins de contraste, avec plus de détails dans les zones sombres et claires
    [flat] Peu de contraste, comme point de départ pour vos propres modifications
    [linear] La lumière telle qu'elle a été mesurée, ce qui paraît sombre
    [embedded] Le profil que l'appareil photo ou une autre application a stocké
   *[file] Un profil importé
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Un profil importé pour { $camera }
   *[any] Un profil importé pour tout appareil photo
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Copier les modifications
develop-copy-edits-hint = Copier les réglages, le style et le profil d'appareil photo de cette photo. Pas ses calques, recadrage, correction d'objectif et réparations
develop-paste-edits = Coller les modifications
develop-paste-edits-hint = Utiliser les réglages copiés pour cette photo
develop-paste-edits-disabled-hint = Copiez d'abord les modifications d'une autre photo
develop-paste-edits-hint-selection = Utiliser les modifications copiées pour toutes les photos sélectionnées
develop-paste-edits-disabled-hint-selection = Copiez d'abord les modifications d'une photo
develop-paste-repairs = Coller les réparations
develop-use-preset-menu = Utiliser un préréglage
develop-reset-edits = Réinitialiser les modifications…
develop-camera-profile-menu = Profil d'appareil photo
develop-camera-profile-disabled-hint = Seules les photos RAW ont un profil d'appareil photo
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = { $count ->
    [one] { $count } paramètre copié
   *[other] { $count } paramètres copiés
}
develop-status-nothing-to-copy = Cette photo n'a aucun réglage à copier
develop-error-copy-edits = Impossible de copier les réglages : { $technical-details }
develop-status-nothing-to-paste = Rien à coller. Copiez d'abord les modifications d'une photo
develop-error-change-edits = Impossible de modifier les modifications : { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Vérification du profil d'appareil photo pour { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}…
develop-error-check-profile = Impossible de vérifier le profil d'appareil photo : { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = { $settings ->
    [one] { $settings } paramètre collé
   *[other] { $settings } paramètres collés
} dans { $changed ->
    [one] { $changed } photo
   *[other] { $changed } photos
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } photo ne peut pas
       *[other] { $unfit } photos ne peuvent pas
    } utiliser le profil d'appareil photo
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } photo a échoué
       *[other] { $failed } photos ont échoué
    }
}
develop-status-profile-used = Profil d'appareil photo « { $name } » utilisé pour { $changed ->
    [one] { $changed } photo
   *[other] { $changed } photos
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } photo ne peut pas
       *[other] { $unfit } photos ne peuvent pas
    } utiliser le profil d'appareil photo
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } photo a échoué
       *[other] { $failed } photos ont échoué
    }
}
develop-status-preset-used = « { $name } » utilisé pour { $changed ->
    [one] { $changed } photo
   *[other] { $changed } photos
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } photo ne peut pas
       *[other] { $unfit } photos ne peuvent pas
    } utiliser le profil d'appareil photo
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } photo a échoué
       *[other] { $failed } photos ont échoué
    }
}
develop-status-reset = { $changed ->
    [one] { $changed } photo réinitialisée
   *[other] { $changed } photos réinitialisées
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } photo ne peut pas
       *[other] { $unfit } photos ne peuvent pas
    } utiliser le profil d'appareil photo
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } photo a échoué
       *[other] { $failed } photos ont échoué
    }
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Rien n'a changé. Les photos ont déjà cet aspect
   *[nonzero] Rien n'a changé. { $unfit ->
        [one] { $unfit } photo ne peut pas
       *[other] { $unfit } photos ne peuvent pas
    } utiliser le profil d'appareil photo
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } photo a échoué
       *[other] { $failed } photos ont échoué
    }
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Réinitialiser les modifications de { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} ?
develop-reset-text = Les réglages, calques, recadrage et réparations sont supprimés. L'historique de chaque photo dans Développement conserve les modifications antérieures.
develop-reset-accept = Réinitialiser les modifications

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Préréglages
develop-save-as-preset = Enregistrer comme préréglage…
develop-save-as-preset-hint = Enregistrer les réglages et le style pour d'autres photos
develop-save-as-preset-disabled-hint = Cette photo n'a aucun réglage à enregistrer
develop-rename-or-delete = Renommer ou supprimer…
develop-no-presets = Aucun préréglage enregistré
develop-save-preset-title = Enregistrer comme préréglage
develop-preset-name-hint = Nom
develop-preset-replace-warning = Cela remplace le préréglage avec le même nom
develop-action-save = Enregistrer
develop-action-replace = Remplacer
develop-action-rename = Renommer
develop-action-delete = Supprimer
develop-action-close = Fermer
develop-action-import = Importer…
develop-action-export = Exporter…
develop-action-export-all = Tout exporter…
# { $name } is the raw preset name.
develop-status-preset-saved = Préréglage « { $name } » enregistré
# { $name } is the raw new preset name.
develop-status-preset-renamed = Préréglage renommé en « { $name } »
develop-status-preset-name-taken = Il existe déjà un préréglage avec ce nom
develop-error-preset-rename = Impossible de renommer le préréglage : { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Préréglage « { $name } » supprimé
develop-error-import-presets-save = Impossible d'enregistrer les préréglages d'importation : { $technical-details }
develop-error-presets-save = Impossible d'enregistrer les préréglages : { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } paramètre
   *[other] { $count } paramètres
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Rien n'est enregistré
develop-rename-disabled-hint = Entrez un nom qui n'est pas encore utilisé

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Ajouter un modèle de calque
develop-templates-menu = Modèles
develop-templates-menu-hint = Utiliser les mêmes calques dans plusieurs photos
develop-no-templates = Pas encore de modèles
develop-save-as-template = Enregistrer comme modèle…
develop-save-as-template-hint = Enregistrer les calques avec leurs masques pour les utiliser dans d'autres photos
develop-save-as-template-disabled-hint = Cette photo n'a pas de calques
develop-manage-templates = Gérer les modèles…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Ajouter { $count ->
    [one] { $count } calque
   *[other] { $count } calques
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } calque
   *[other] { $count } calques
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Ce masque a été peint pour une autre photo. Vérifiez s'il convient
    [found-subject] Cela a été recherché à nouveau dans cette photo. Vérifiez s'il s'agit de la bonne zone
   *[missing-subject] Rien de approprié n'a été trouvé dans cette photo, donc le calque est masqué. Choisissez sa zone, puis affichez le calque
}.{ "\u000A" }Cliquez pour retirer ce signe.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = { $added ->
    [one] { $added } calque ajouté
   *[other] { $added } calques ajoutés
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } calque sans zone correspondante est masqué
       *[other] { $missing } calques sans zone correspondante sont masqués
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Vérifiez les masques marqués ⚠
}
develop-layer-templates-title = Modèles de calques
# { $name } is the raw template name.
develop-status-template-saved = Modèle « { $name } » enregistré
# { $name } is the raw new template name.
develop-status-template-renamed = Modèle renommé en « { $name } »
# { $name } is the raw deleted template name.
develop-status-template-deleted = Modèle « { $name } » supprimé
develop-status-no-layers-to-save = Il n'y a pas de calques à enregistrer
develop-error-template-save = Impossible d'enregistrer le modèle : { $technical-details }
develop-error-templates-save = Impossible d'enregistrer les modèles : { $technical-details }
develop-error-templates-import = Impossible d'importer les modèles de calques : { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = { $count ->
    [one] { $count } modèle importé
   *[other] { $count } modèles importés
} depuis { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Conflits renommés ; noms finaux : { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Vérifiez les masques marqués ⚠ après les avoir appliqués
}
develop-status-template-gone = Un modèle n'est plus enregistré
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = { $count ->
    [one] { $count } modèle exporté
   *[other] { $count } modèles exportés
} vers { $path }
develop-error-templates-export = Impossible d'exporter les modèles de calques : { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Ajout de « { $name } »…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Ajout de « { $name } » à { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}…
develop-error-add-layers = Impossible d'ajouter les calques : { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Calques ajoutés à { $changed ->
    [one] { $changed } photo
   *[other] { $changed } photos
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Vérifiez les masques de { $check ->
        [one] { $check } photo
       *[other] { $check } photos
    } dans Développement, marqués ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } photo a échoué
       *[other] { $failed } photos ont échoué
    }
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Modèles de calques
develop-save-template-title = Enregistrer les calques comme modèle
develop-template-name-hint = Nom, comme Portrait
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Uniquement les sélectionnés ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Toute la pile ({ $count })
develop-template-masks-note = Les masques sont également enregistrés. Les sujets, personnes et le ciel sont recherchés à nouveau dans chaque photo.
develop-template-replace-warning = Cela remplace le modèle avec le même nom

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Corriger l'objectif
develop-lens-correct-hint = Désactivez pour comparer. Les paramètres sont conservés.
develop-lens-profile-title = Profil
develop-lens-manual-title = Manuel
develop-lens-reset = Réinitialiser
develop-lens-fringes-title = Franges sur les bords clairs
develop-lens-zoom-hint = Zoomez à 100 % pour le juger.
develop-lens-applies-hint = S'applique à toute la photo, avant tous les calques.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Distortion
develop-lens-corners = Coins
develop-lens-red-cyan = Rouge / Cyan
develop-lens-blue-yellow = Bleu / Jaune
develop-lens-purple = Violet
develop-lens-green = Vert
develop-lens-use-profile = Utiliser le profil d'objectif
develop-lens-use-profile-hint = De Lensfun, d'un profil XML importé ou de la photo elle-même
develop-lens-choose = Choisir l'objectif…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Importer des profils d'objectif Lensfun XML ou XML.GZ
develop-lens-source-database = Base de données
develop-lens-source-database-hint = De Lensfun ou d'un profil que vous avez importé
develop-lens-source-embedded = De la photo
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Stocké dans la photo par l'appareil photo
# { $name } is the raw detected lens name.
develop-lens-found = Trouvé : { $name }
develop-lens-photo-contains-profile = La photo contient un profil.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Non trouvé avec certitude : { $lens }
   *[unknown] La photo ne contient pas le nom de l'objectif.
}
develop-lens-finished-photo-hint = Beaucoup d'appareils photo corrigent déjà les photos finies. Vérifiez d'abord les lignes droites.
develop-lens-search-hint = Recherchez, par exemple : 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (importé)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Aucun objectif trouvé
    [some] { $count } trouvé(s)
   *[capped] { $shown } sur { $count } affiché(s)
}
develop-lens-focal-length-hint = Distance focale
develop-lens-aperture-hint = Ouverture. Nécessaire pour corriger les coins sombres
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] La photo ne contient pas cela, ou pas sous une forme connue
   *[database] Non mesuré pour cet objectif
}
develop-lens-remove-fringes = Supprimer les franges de couleur
develop-error-lens-correction = Cette correction d'objectif ne peut pas être utilisée : { $technical-details }
develop-status-lens-profile-unusable = Ce profil d'objectif ne peut pas être utilisé pour cette photo
develop-error-lens-profiles-import = Impossible d'importer les profils d'objectif : { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Profils Lensfun XML
develop-status-lens-profile-already-imported = Ce fichier de profil d'objectif est déjà importé
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = { $added ->
    [one] { $added } entrée de profil d'objectif importée
   *[other] { $added } entrées de profil d'objectif importées
}{ $renamed-shape ->
    [none] { "" }
    [one] { " ; renommé " }« { $old-1 } » → « { $new-1 } »
    [two] { " ; renommés " }« { $old-1 } » → « { $new-1 } », « { $old-2 } » → « { $new-2 } »
    [three] { " ; renommés " }« { $old-1 } » → « { $new-1 } », « { $old-2 } » → « { $new-2 } », « { $old-3 } » → « { $new-3 } »
   *[more] { " ; renommés " }« { $old-1 } » → « { $new-1 } », « { $old-2 } » → « { $new-2 } », « { $old-3 } » → « { $new-3 } », et { $more } de plus
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Profil d'appareil photo
develop-look-profile-label-hint = Comment la lumière mesurée par l'appareil photo devient des couleurs
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Le profil n'est pas utilisé : { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Utiliser pour les nouvelles photos de { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Couleur
    [film] Film
    [cinema] Cinéma
    [black-white] N&B
   *[imported] Importé
}
develop-look-empty-hint = Importez des tables de couleurs (.cube) pour les utiliser ici.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Tables de couleurs (.cube) et profils d'appareil photo (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ « { $name } » n'est pas utilisé : { $technical-details }
develop-look-amount = Quantité
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Aucun
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Styles
   *[some] Styles : { $name }
}
develop-look-remove-from-list = Retirer de la liste
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Retirer « { $name } » de la liste. Les photos qui l'utilisent restent telles quelles et vous pouvez l'importer à nouveau
develop-error-look-previews = Impossible d'afficher les styles : { $technical-details }
develop-error-look-list-store = Impossible d'enregistrer la liste des styles : { $technical-details }
develop-error-look-import = Impossible d'importer le style : { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Style « { $name } » importé
    [profile-camera] Profil « { $name } » importé pour { $camera }
   *[profile] Profil « { $name } » importé
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Styles et profils d'appareil photo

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
develop-layers-add-menu = + Calque
develop-layers-add-question = Quelle zone doit-il modifier ?
develop-layers-whole-photo = Toute la photo
develop-layers-add-menu-hint = Ajouter un calque avec tous les réglages, pour toute la photo ou une partie
develop-layers-action-group = Grouper
develop-layers-action-duplicate = Dupliquer
develop-layers-action-ungroup = Dissocier
develop-layers-save-as-template = Enregistrer comme modèle…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Grouper les calques sélectionnés
develop-layers-duplicate-hint = Dupliquer les calques sélectionnés
develop-layers-delete-hint = Supprimer les calques sélectionnés
develop-layers-select-first-hint = Sélectionnez d'abord un calque
develop-layers-nodes-toggle = Nœuds
develop-layers-nodes-toggle-hint = Afficher les calques et masques comme nœuds connectés, pour déplacer les masques entre calques
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Ajuster toute la photo
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Afficher ou masquer
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Afficher les calques de ce groupe
   *[expanded] Masquer les calques de ce groupe
}
develop-layers-color-tag-hint = Changer la couleur
develop-layers-move-down-hint = Descendre
develop-layers-move-up-hint = Monter
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Double-cliquez pour renommer, clic droit pour plus.{ "\u000A" }{ $modifiers }+clic et Maj+clic sélectionnent plusieurs calques.
develop-layers-opacity = Opacité
develop-layers-blend-mode = Mode de fusion
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Groupe avec { $count ->
    [one] { $count } calque
   *[other] { $count } calques
}
develop-layers-add-for = Ajouter un calque pour

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Zone
develop-layers-add-area-hint = Ajouter une zone au masque de ce calque
develop-layers-show-mask = Afficher le masque
develop-layers-show-mask-hint = Colorer la zone masquée en rouge. Les calques sans modifications l'affichent toujours
develop-layers-whole-photo-mask-note = Le calque modifie toute la photo.
develop-layers-edit-mask-hint = Modifier ce masque
develop-layers-remove-hint = Retirer
develop-layers-feather = Adoucissement
develop-layers-edge-smoothness = Douceur des bords
develop-layers-edge-smoothness-hint = Ignorer le bruit et les textures fines dans les plages de luminosité et de couleur
develop-layers-density = Densité
develop-layers-invert = Inverser
develop-layers-linear-gradient-note = Glissez les poignées sur la photo. L'effet maximal commence au vert.
develop-layers-radial-gradient-note = Glissez les poignées sur la photo : vert déplace, rouge redimensionne, bleu fait pivoter.
develop-layers-brush-paint = Peindre
develop-layers-brush-paint-hint = Ajouter au masque
develop-layers-brush-erase = Effacer
develop-layers-brush-erase-hint = Retirer du masque (ou maintenir Alt en peignant)
develop-layers-brush-clear = Effacer tout
develop-layers-darkest = Plus sombre
develop-layers-brightest = Plus clair
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Douceur
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Choisir dans la photo
develop-layers-pick-luminance-hint = Cliquez sur la photo pour sélectionner sa luminosité à cet endroit
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Sélectionné par couleur. Si quelque chose manque, dessinez un autre cadre avec l'outil Sujet ou peignez avec le pinceau.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Si quelque chose manque ou est en trop, ajoutez un pinceau.
develop-layers-brush-size = Taille
develop-layers-brush-hardness = Dureté
develop-layers-brush-strength = Force
develop-layers-pen-pressure = Pression du stylet
develop-layers-brush-note = Glissez sur la photo pour peindre. [ et ] changent la taille.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Cliquez pour retirer
develop-areas-pick-color-hint = Cliquez sur une couleur dans la photo. Maj+clic ajoute une autre couleur
develop-areas-tolerance = Tolérance
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG de l'appareil photo
    [before] Avant
    [guides] Dessinez des lignes le long des bords qui devraient être verticaux ou horizontaux
    [repair] Cliquez sur une tache ou un œil rouge, ou peignez dessus
    [brush-dodge] Peignez pour éclaircir. Alt annule
    [brush-burn] Peignez pour assombrir. Alt annule
    [brush] Peignez. Alt efface
    [linear] Glissez de l'effet maximal à où il se termine
    [radial] Glissez du centre vers le bord
    [luminance] Cliquez sur la luminosité pour sélectionner
    [range-color] Cliquez sur la couleur pour sélectionner. Maj+clic ajoute une autre couleur
    [hue] Cliquez sur une couleur ou choisissez-la dans la roue chromatique
    [subject] Dessinez un cadre autour du sujet entier
    [mixer-color] Cliquez sur la couleur à modifier
    [grey] Cliquez sur quelque chose qui devrait être gris
   *[color-chart] Déplacez les coins vers ceux des 24 patchs couleur
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Personne entière
    [head] Tête
    [hair] Cheveux
    [clothes] Vêtements
    [face-skin] Peau du visage
    [body-skin] Peau du corps
    [eyes] Yeux
    [irises] Iris
    [eyebrows] Sourcils
    [lips] Lèvres
   *[teeth] Dents
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Avec les vêtements et ce qu'ils tiennent
    [head] Cheveux, visage, chapeaux et lunettes, sans le cou
    [hair] Également les barbes, si elles sont longues
    [clothes] Tout ce qu'ils portent
    [face-skin] Sans les yeux, sourcils et la bouche, par exemple pour la lisser
    [body-skin] Cou, bras, mains et jambes
    [eyes] Tout entre les paupières des deux yeux
    [irises] La partie colorée des deux yeux, avec les pupilles
    [eyebrows] Les deux sourcils
    [lips] Sans l'intérieur de la bouche
   *[teeth] L'intérieur d'une bouche ouverte
}
# Also the "People" menu button of the layers panel.
develop-people-name = Personnes
develop-people-retouch-label = Retouche
develop-people-remove-blemishes = Supprimer les imperfections
develop-people-remove-blemishes-hint = Réparer les boutons et petites taches sur les visages. Ensuite, vous pouvez modifier chaque réparation
develop-people-remove-red-eyes = Supprimer les yeux rouges
develop-people-remove-red-eyes-hint = Rendre sombres les pupilles qui sont rouges à cause du flash
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Lisser la peau
    [brighten-eyes] Éclaircir les yeux
   *[whiten-teeth] Blanchir les dents
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Ajouter un calque qui rend la peau plus uniforme et conserve ses pores. Modifiez-le dans l'onglet Détail
    [brighten-eyes] Ajouter un calque qui rend tous les yeux plus clairs et plus nets
   *[whiten-teeth] Ajouter un calque qui rend les dents plus claires et moins jaunes
}
develop-people-choose = Choisir des personnes…
develop-people-choose-hint = Rechercher à nouveau les personnes dans cette photo, pour n'en sélectionner que certaines
develop-people-everyone = Tout le monde
develop-people-everyone-hint = Sélectionner ces parties de toutes les personnes
develop-people-person-hint = Sélectionner uniquement cette personne. Cliquez sur d'autres pour les ajouter
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Personne { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Nœuds
develop-nodes-photo = Photo
develop-nodes-look = Style
develop-nodes-result = Résultat
develop-nodes-mask = Masque
develop-nodes-drag-layer-hint = Glissez-le sur un autre calque pour changer l'ordre
develop-nodes-drag-mask-hint = Glissez-le sur un autre calque pour l'y utiliser. Si celui-ci a un masque, ils sont échangés
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } calque
   *[other] { $count } calques
}
develop-nodes-mask-empty = Vide
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Normal
    [multiply] Multiplier
    [screen] Écran
    [overlay] Superposition
    [soft-light] Lumière douce
    [hard-light] Lumière crue
    [color] Couleur
    [luminosity] Luminosité
    [hue] Teinte
    [saturation] Saturation
    [difference] Différence
    [lighter-color] Couleur plus claire
   *[darker-color] Couleur plus sombre
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Ajouter
    [subtract] Soustraire
   *[intersect] Intersection
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Dégradé linéaire
    [radial-gradient] Dégradé radial
    [brightness-range] Plage de luminosité
    [color-range] Plage de couleur
    [color-wheel] Roue chromatique
    [brush] Pinceau
    [subject] Sujet
    [people] { $parts }
    [sky] Ciel
    [ai-subject] Sujet IA
   *[ai-sky] Ciel IA
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = { $count ->
    [one] { $count } calque supprimé
   *[other] { $count } calques supprimés
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = { $count ->
    [one] { $count } calque dupliqué
   *[other] { $count } calques dupliqués
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = { $count ->
    [one] { $count } calque groupé
   *[other] { $count } calques groupés
}
develop-status-group-dissolved = Groupe dissous
# { $name } is the raw name of the added layer.
develop-status-layer-added = Calque ajouté : { $name }
develop-status-looking-for-subject = Recherche du sujet…
develop-status-subject-selected = Sujet sélectionné. Améliorez-le avec plus de cadres ou le pinceau
develop-status-looking-for-sky = Recherche du ciel…
develop-status-sky-selected = Ciel sélectionné. Améliorez-le avec le pinceau
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Recherche de personnes…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Aucun visage trouvé
    [one] Un visage trouvé
   *[many] { $count } visages trouvés
}
develop-status-no-face-found = Aucun visage n'a été trouvé. Vérifiez si les bonnes choses sont sélectionnées
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Sélectionné : { $name }. Choisissez plus de parties à droite
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Masques des deux calques échangés
   *[moved] Masque déplacé vers l'autre calque
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Impossible de supprimer les calques : { $technical-details }
develop-error-layers-duplicate = Impossible de dupliquer les calques : { $technical-details }
develop-error-layers-toggle = Impossible de basculer les calques : { $technical-details }
develop-error-layers-group = Impossible de grouper les calques : { $technical-details }
develop-error-layers-ungroup = Impossible de dissocier : { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Impossible de basculer le calque : { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Impossible de déplacer le calque : { $technical-details }
develop-error-layer-color-tag = Impossible de définir l'étiquette de couleur : { $technical-details }
develop-error-layer-thumbnail = Impossible de rendre la miniature du calque : { $technical-details }
develop-error-layer-rename = Impossible de renommer le calque : { $technical-details }
develop-error-layer-opacity = Impossible de définir l'opacité : { $technical-details }
develop-error-layer-blend-mode = Impossible de définir le mode de fusion : { $technical-details }
develop-error-layer-adjustments = Impossible de modifier les réglages : { $technical-details }
develop-error-mask-combine = Impossible de définir le mode de combinaison : { $technical-details }
develop-error-mask-remove = Impossible de retirer le masque : { $technical-details }
develop-error-mask-feather = Impossible de définir l'adoucissement : { $technical-details }
develop-error-mask-edge-smoothness = Impossible de définir la douceur des bords : { $technical-details }
develop-error-mask-density = Impossible de définir la densité : { $technical-details }
develop-error-mask-invert = Impossible d'inverser le masque : { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Impossible de modifier le masque : { $technical-details }
develop-error-mask-clear-strokes = Impossible d'effacer les traits : { $technical-details }
develop-error-mask-add = Impossible d'ajouter le masque : { $technical-details }
develop-error-layer-add = Impossible d'ajouter le calque : { $technical-details }
develop-error-range-color-pick = Impossible de choisir une couleur de plage : { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Rien sélectionné : { $technical-details }
develop-error-nothing-changed = Rien n'a changé : { $technical-details }
develop-error-mask-move = Impossible de déplacer le masque : { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Ratio
develop-crop-ratio-free = Libre
develop-crop-ratio-original = Original
develop-crop-swap = Échanger
develop-crop-swap-hint = Échanger la largeur et la hauteur
develop-crop-straighten = Redresser
develop-crop-perspective-vertical = Vertical
develop-crop-perspective-horizontal = Horizontal
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Gauche
develop-crop-turn-left-hint = Tourner de 90° dans le sens antihoraire
develop-crop-turn-right = ⟳ Droite
develop-crop-turn-right-hint = Tourner de 90° dans le sens horaire
develop-crop-flip = Retourner
develop-crop-flip-hint = Échanger gauche et droite
develop-crop-reset = Réinitialiser
develop-crop-reset-hint = Afficher toute la photo telle qu'elle a été prise
# Shared by the crop and the repair tool.
develop-done = Terminé
develop-crop-done-hint = Fermer l'outil de recadrage (Entrée)
develop-crop-straighten-by-lines = Redresser par lignes
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Niveau
    [vertical] Vertical
   *[full] Complet
}
develop-crop-upright-hint = { $upright ->
    [level] Tourner uniquement la photo, par les lignes qui y sont trouvées
    [vertical] Rendre les murs et autres lignes verticales parallèles, par les lignes qui y sont trouvées
   *[full] Rendre les lignes verticales et horizontales parallèles, par les lignes qui y sont trouvées
}
develop-crop-draw-lines = Dessiner des lignes
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Dessinez le long des bords qui devraient être verticaux ou horizontaux. Une ligne fait pivoter la photo. Deux du même type corrigent aussi la perspective
develop-crop-remove-lines = Retirer les lignes
develop-crop-remove-lines-hint = La photo reste telle quelle
develop-status-crop-line-too-strong = Cette ligne nécessiterait une correction trop forte
develop-status-looking-for-lines = Recherche de lignes…
develop-status-photo-straightened = Photo redressée

# The repair tool.
develop-error-repairs-place = Impossible de placer les réparations : { $technical-details }
develop-error-repair-move = Impossible de déplacer la réparation : { $technical-details }
develop-error-repair-source-move = Impossible de déplacer la source : { $technical-details }
develop-error-nothing-repaired = Rien réparé : { $technical-details }
develop-error-repair-delete = Impossible de supprimer la réparation : { $technical-details }
develop-status-repair-deleted = Réparation supprimée
develop-error-repair-change = Impossible de modifier la réparation : { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Réparation { $number } sur { $count }
develop-repair-new = Nouvelles réparations
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Correction
    [clone] Clonage
   *[red-eye] Œil rouge
}
develop-repair-kind-hint = { $kind ->
    [heal] Utiliser la structure d'une autre partie, avec la couleur et la luminosité autour de la tache
    [clone] Copier une autre partie telle quelle
   *[red-eye] Rendre une pupille rouge sombre. Tout le reste dans le cercle reste
}
develop-repair-size = Taille
develop-repair-softness = Douceur
develop-repair-other-source = Autre source
develop-repair-other-source-hint = Utiliser une autre partie de la photo. Vous pouvez aussi glisser le cercle blanc
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Supprimer cette réparation
develop-repair-delete-all = Tout supprimer
develop-error-repairs-delete = Impossible de supprimer les réparations : { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = { $count } réparations supprimées
develop-repair-note = Les réparations modifient la photo sous tous les calques et réglages.

# The repair search.
develop-repair-search-dust = Poussière
develop-repair-search-sensitivity = Sensibilité
develop-repair-search-dust-hint = Réparer les petites taches sombres sur les zones lisses, par exemple dans le ciel
develop-repair-search-find-dust = Rechercher la poussière
develop-repair-search-skin = Peau
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Réparer les boutons et petites taches sur les visages. Les grains de beauté sombres restent. Cliquez sur un cercle pour modifier ou supprimer une réparation
develop-repair-search-find-blemishes = Rechercher les imperfections
develop-repair-search-eyes = Yeux
develop-repair-search-red-eyes-hint = Rendre sombres les pupilles qui sont rouges à cause du flash. Pour en corriger une à la main, choisissez Œil rouge ci-dessus et cliquez dessus
develop-repair-search-find-red-eyes = Rechercher les yeux rouges
develop-repair-search-all = Toutes les réparations
develop-repair-search-copy = Copier
develop-repair-search-copy-hint = Pour d'autres photos avec la même poussière. Pour coller dans plusieurs photos, sélectionnez-les dans la Bibliothèque et faites un clic droit sur l'une d'elles
develop-repair-search-paste = Coller
develop-repair-search-paste-hint = Réparer les mêmes endroits du capteur de l'appareil photo dans cette photo
develop-status-looking-for-dust = Recherche de poussière…
develop-status-looking-for-blemishes = Recherche d'imperfections…
develop-status-looking-for-red-eyes = Recherche d'yeux rouges…
develop-status-pasting-repairs = Collage des réparations…
develop-status-no-repairs-to-copy = Rien à copier. Les yeux rouges sont à un autre endroit dans les autres photos
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] { $count } réparation copiée
   *[other] { $count } réparations copiées
}
develop-error-repairs-find = Impossible de trouver les réparations : { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Aucun œil rouge trouvé
develop-status-no-red-eyes-found-with-outside = Aucun œil rouge trouvé. { $outside } ne correspond(ent) pas à cette photo
develop-status-nothing-new-to-repair = Rien de nouveau à réparer
develop-status-nothing-new-to-repair-with-outside = Rien de nouveau à réparer. { $outside } ne correspond(ent) pas à cette photo
develop-status-repairs-added = { $count ->
    [one] { $count } réparation ajoutée
   *[other] { $count } réparations ajoutées
}
develop-status-repairs-added-with-outside = { $count ->
    [one] { $count } réparation ajoutée. { $outside } ne correspond pas à cette photo
   *[other] { $count } réparations ajoutées. { $outside } ne correspondent pas à cette photo
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Réparation de { $count } photo…
   *[other] Réparation de { $count } photos…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Impossible de coller les réparations : { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] { $changed } photo réparée
   *[other] { $changed } photos réparées
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] { $changed } photo réparée
   *[other] { $changed } photos réparées
}. { $outside ->
    [one] { $outside } réparation n'a pas correspondu
   *[other] { $outside } réparations n'ont pas correspondu
}
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] { $changed } photo réparée
   *[other] { $changed } photos réparées
}. { $failed ->
    [one] { $failed } photo a échoué
   *[other] { $failed } photos ont échoué
}
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] { $changed } photo réparée
   *[other] { $changed } photos réparées
}. { $outside ->
    [one] { $outside } réparation n'a pas correspondu
   *[other] { $outside } réparations n'ont pas correspondu
}. { $failed ->
    [one] { $failed } photo a échoué
   *[other] { $failed } photos ont échoué
}

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Ajuster { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Zoom avant (molette de défilement)
develop-canvas-fit-hint = Ajuster à la fenêtre (double-clic sur la photo)
develop-canvas-zoom-out-hint = Zoom arrière (molette de défilement)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Choisissez-en une dans la bibliothèque

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Ouverture…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Avant
develop-focus-before-hint = Afficher la photo sans modifications
develop-focus-compare-hint = Non modifiée à gauche, modifiée à droite
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Afficher à nouveau les panneaux
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Quitter
develop-focus-exit-hint = { $hint } ou Échap

# The focus points.
develop-focus-points-name = Points de mise au point
develop-focus-points-hint = Afficher où l'appareil photo a fait la mise au point
develop-focus-points-unavailable = L'appareil photo n'a stocké aucun point de mise au point dans cette photo

# The camera JPEG.
develop-camera-jpeg-name = JPEG de l'appareil photo
develop-camera-jpeg-hint = Afficher le JPEG que l'appareil photo a fait, sans vos modifications
develop-camera-jpeg-opening = Ouverture du JPEG…
develop-error-camera-jpeg-cannot-show = Le JPEG ne peut pas être affiché : { $technical-details }
develop-error-camera-jpeg-show = Impossible d'afficher le JPEG : { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Glissez pour voir une autre partie, ou cliquez sur la photo
develop-error-loupe-update = Impossible de mettre à jour la vue 100 % : { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = La bibliothèque n'affiche aucune photo
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } sur { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, copie { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, recadrée
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Curseur
    [repair] Réparation
    [gray] Gris
    [brush] Pinceau
    [linear] Linéaire
    [radial] Radial
    [brightness] Luminosité
    [color] Couleur
    [wheel] Roue
    [subject] Sujet
    [dodge] Densité+
    [sky] Ciel
   *[filmstrip] Pellicule
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Sélectionner des calques et glisser les poignées de masque
develop-tool-repair-help = Supprimer la poussière, les imperfections et les lignes fines
develop-tool-grey-help = Cliquez sur quelque chose qui devrait être gris neutre pour définir la balance des blancs
develop-tool-dodge-help = Densité+ et densité- : peindre des parties de la photo plus claires ou plus sombres, petit à petit
develop-tool-compare-hint = Vue partagée : non modifiée à gauche, modifiée à droite. Glissez le séparateur
develop-tool-filmstrip-hint = Afficher les photos de la bibliothèque en dessous
develop-tool-export-hint = Ajouter la photo ouverte à la file d'exportation
develop-tool-export-name = Exporter
develop-tool-mask-name = Masque
develop-tool-people-select-label = Sélectionner
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Peindre la zone qu'un calque modifie ({ $shortcut }).
    Ajoute au masque du calque sélectionné. Si l'arrière-plan est sélectionné, cela crée un calque ({ $command }+Z le retire).
develop-tool-brush-help-no-shortcut = Peindre la zone qu'un calque modifie.
    Ajoute au masque du calque sélectionné. Si l'arrière-plan est sélectionné, cela crée un calque ({ $command }+Z le retire).
develop-tool-linear-help = Glisser sur la photo pour un dégradé d'un côté à l'autre.
    Ajoute au masque du calque sélectionné. Si l'arrière-plan est sélectionné, cela crée un calque ({ $command }+Z le retire).
develop-tool-radial-help = Glisser sur la photo pour un dégradé rond.
    Ajoute au masque du calque sélectionné. Si l'arrière-plan est sélectionné, cela crée un calque ({ $command }+Z le retire).
develop-tool-brightness-help = Cliquer sur la photo pour sélectionner tout ce qui a cette luminosité.
    Ajoute au masque du calque sélectionné. Si l'arrière-plan est sélectionné, cela crée un calque ({ $command }+Z le retire).
develop-tool-color-help = Cliquer sur la photo pour sélectionner tout ce qui a cette couleur.
    Ajoute au masque du calque sélectionné. Si l'arrière-plan est sélectionné, cela crée un calque ({ $command }+Z le retire).
develop-tool-wheel-help = Sélectionner une plage de couleurs dans une roue chromatique.
    Ajoute au masque du calque sélectionné. Si l'arrière-plan est sélectionné, cela crée un calque ({ $command }+Z le retire).
develop-tool-subject-help = Dessiner un cadre autour de quelque chose pour le sélectionner.
    Ajoute au masque du calque sélectionné. Si l'arrière-plan est sélectionné, cela crée un calque ({ $command }+Z le retire).
develop-tool-sky-help = Sélectionner le ciel, sans ses reflets.
    Ajoute au masque du calque sélectionné. Si l'arrière-plan est sélectionné, cela crée un calque ({ $command }+Z le retire).
develop-tool-people-help = Retoucher des personnes ou sélectionner leurs cheveux, peau, yeux ou autres parties.
    La sélection ajoute au masque du calque sélectionné. Si l'arrière-plan est sélectionné, cela crée un calque ({ $command }+Z le retire).
develop-tool-mask-help = Colorer le masque du calque sélectionné en rouge ({ $shortcut }).
    Les calques sans modifications l'affichent toujours.
develop-tool-mask-help-no-shortcut = Colorer le masque du calque sélectionné en rouge.
    Les calques sans modifications l'affichent toujours.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Sélectionnez des photos dans la Bibliothèque ou ouvrez-en une dans Développement pour imprimer.
print-photos-not-loaded = Impossible de charger les photos sélectionnées.
print-photos-to-print = Photos à imprimer :
print-photo-number = Photo { $number }
print-save-as-pdf = Enregistrer comme PDF…
print-print = Imprimer
print-presets-title = Préréglages
print-my-presets = Mes préréglages
print-save-as-preset = Enregistrer comme préréglage…
print-save-as-preset-hint = Enregistrer les paramètres actuels pour les réutiliser
# { $name } is the raw preset name.
status-print-preset-deleted = Préréglage d'impression « { $name } » supprimé
error-print-presets-save = Impossible d'enregistrer les préréglages : { $technical-details }
status-print-preset-saved = Préréglage d'impression « { $name } » enregistré
print-preset-new-name = Nouveau nom de « { $name } »
print-preset-name-label = Nom du préréglage
print-preset-name-taken = Un autre préréglage a ce nom
status-print-preset-renamed = Préréglage d'impression renommé en « { $name } »
print-printer = Imprimante
print-no-printers = Aucune imprimante trouvée. Enregistrez comme PDF à la place.
print-choose-printer = Choisir une imprimante
print-printer-default = { $name } (par défaut)
print-copies = Copies :
print-layout = Disposition
print-template = Modèle
print-layout-template = { $template ->
    [single-image] Image unique
    [contact-sheet] Planche contact
   *[picture-package] Package d'images
}
print-rotate-to-fit = Pivoter pour ajuster
print-alignment = Alignement
print-alignment-value = { $alignment ->
   *[center] Centre
    [top-left] Haut gauche
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Lignes : " }
print-columns-prefix = { "Colonnes : " }
print-spacing-prefix = { "Espacement : " }
print-cells = Cellules :
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Ajouter une cellule
print-page = Page
print-paper = Papier
print-paper-custom = Personnalisé
print-orientation = Orientation
print-orientation-value = { $orientation ->
   *[portrait] Portrait
    [landscape] Paysage
}
print-margins = Marges (mm) :
print-margin-side = { $side ->
    [top] { "H " }
    [right] { "D " }
    [bottom] { "B " }
   *[left] { "G " }
}
print-output = Sortie
print-dpi-prefix = { "PPP : " }
print-sharpening = Accentuation
print-sharpening-value = { $preset ->
    [none] Aucune
    [print-glossy] Impression brillante
    [print-matte] Impression mate
   *[screen] Écran
}
print-sharpening-amount = Quantité
print-nothing-to-preview = Rien à prévisualiser.
print-page-of = Page { $current } sur { $total }
print-guides = Guides
print-choose-printer-first = Choisissez d'abord une imprimante.
print-printer-gone = L'imprimante a disparu. Choisissez-en une autre.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Mettre à jour avec les paramètres actuels
print-preset-rename-menu = Renommer…
print-preset-changed-hint = Les paramètres ont changé depuis. Cliquez pour réutiliser le préréglage.
print-preset-apply-hint = Cliquez pour appliquer ce préréglage

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (copie de l'original)
export-format-unknown = Inconnu
export-overwrite-policy = { $policy ->
   *[ask] Demander
    [rename] Renommer
    [skip] Ignorer
    [overwrite] Écraser
}
export-status-wait-finished = Attendez que l'exportation en cours soit terminée, ou arrêtez-la
export-status-dropped = { $count ->
    [one] { $count } photo d'avant, sans fichier encore : plus dans la file
   *[other] { $count } photos d'avant, sans fichier encore : plus dans la file
}
export-status-preset-missing = Le préréglage d'exportation « { $name } » du projet n'existe plus
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , copie { $copy }
} ajouté à la file d'exportation : { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}{ $project-kind ->
    [same] { "" }
    [folder] . Le projet de la première photo décide du dossier et du filigrane
   *[different] . Le projet de la première photo décide du filigrane
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , copie { $copy }
} est déjà dans la file d'exportation
export-status-left-over = { $count ->
    [one] { $count } photo restante de la dernière exportation. Videz la file pour en exporter d'autres
   *[other] { $count } photos restantes de la dernière exportation. Videz la file pour en exporter d'autres
}
export-queue-header = { $count ->
    [one] { $count } photo dans la file
   *[other] { $count } photos dans la file
}
export-queue-clear = Vider
export-queue-empty = Aucune photo dans la file. Choisissez Exporter dans Développement ou la Bibliothèque.
export-queue-remove-hint = Retirer de la file. La photo reste dans la bibliothèque
export-queue-photo-label-copy = { $filename }, copie { $number }
export-action-publish = Publier…
export-action-export-and-publish = Exporter et publier…
export-action-publish-hint = Demande d'abord la galerie et ce que les visiteurs peuvent faire
export-action-not-ready-hint = Mettez d'abord des photos dans la file et choisissez où les enregistrer
export-action-export = Exporter
export-action-export-hint = Exporter les photos dans la file
export-camera-jpeg = JPEG de l'appareil photo des paires RAW+JPEG
export-camera-jpeg-publish-hint = Publie le JPEG que l'appareil photo a fait, sans vos modifications
export-camera-jpeg-hint = Exporte le JPEG que l'appareil photo a fait, sans vos modifications, mais avec tous les paramètres ci-dessous. Les autres photos sont exportées normalement.
export-camera-jpeg-disabled-hint = Les copies de l'original sont toujours le fichier RAW
export-watermark = Filigrane
export-file = Fichier
export-format = Format
export-quality = Qualité
export-lossless = Sans perte
export-lossless-hint = Conserve chaque pixel tel quel. Les fichiers sont beaucoup plus grands
export-bit-depth = Profondeur de bits
export-bit-depth-value = { $depth ->
    [bits-8] 8 bits
   *[bits-16] 16 bits
}
export-hdr-color-space-hint = Espace colorimétrique : Rec. 2020, 10 bits
export-hdr-jpeg-hint = Le fichier contient aussi la photo habituelle, donc elle s'affiche correctement partout. Les applications et écrans avec HDR affichent les hautes lumières plus claires (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Le fichier ne contient que la photo plus claire (HDR10). Les applications sans HDR peuvent l'afficher trop sombre ou trop claire. Les fichiers JPEG s'affichent correctement partout.
export-hdr = HDR : hautes lumières plus claires que le blanc
export-hdr-disabled-hint = Choisissez d'abord un espace colorimétrique au lieu de votre propre profil
export-color-space = Espace colorimétrique
export-profile = Profil…
export-profile-hint = Utiliser un fichier ICC pour RVB ou CMJN, par exemple celui de votre laboratoire d'impression.
export-intent = Intention
export-intent-hint = Ce qui arrive aux couleurs qui ne peuvent pas être imprimées. Perceptuelle compresse toutes les couleurs pour leur faire de la place, et colorimétrique relative ne fait que les couper. Les profils sans tables font toujours ce dernier.
export-status-cmyk-profile = Ce profil est pour CMJN. Il fonctionne avec les fichiers JPEG et TIFF
error-export-profile = Le profil ne peut pas être utilisé : { $technical-details }
export-size = Taille
export-resize = Redimensionner
export-enlarge-hint = Les photos plus petites que la taille choisie reçoivent de nouveaux détails d'un réseau sur cet ordinateur, jusqu'à quatre fois la largeur. Prend quelques secondes par photo avec une carte graphique, et des minutes sans
export-enlarge-no-size = Choisissez une taille pour agrandir les photos
export-sharpen-for = Accentuer pour
export-sharpen-preset = { $preset ->
    [off] Désactivé
    [screen] Écran
    [print-glossy] Impression brillante
   *[print-matte] Impression mate
}
export-amount = Quantité
export-metadata = Métadonnées
export-metadata-copy-hint = Une copie de l'original conserve toutes ses métadonnées, y compris les champs personnalisés et l'emplacement. Les choix de métadonnées d'exportation ne sont pas appliqués.
error-export-metadata-fields = Impossible de lister les champs de métadonnées personnalisés : { $technical-details }
export-metadata-include = Inclure
export-metadata-choice = { $choice ->
   *[all] Toutes
    [none] Aucune
    [custom] Personnalisé
}
export-metadata-camera = Appareil photo, exposition et date
export-metadata-location = Emplacement (GPS)
export-metadata-description = Titre et légende
export-metadata-comments = Commentaires
export-metadata-copyright = Copyright et créateur
export-metadata-keywords = Mots-clés
export-metadata-rating = Évaluation et étiquette de couleur
export-metadata-edits = Modifications de Lumenark
export-metadata-edits-hint = Les autres pourraient voir comment vous avez modifié la photo
export-metadata-custom-fields = Champs de métadonnées personnalisés
export-metadata-no-custom-fields = Il n'y a pas encore de champs personnalisés. Vous pouvez les ajouter dans Paramètres, sur la page Métadonnées.
export-metadata-select-all = Tout sélectionner
export-metadata-select-none = Tout désélectionner
export-watermark-copy-hint = Une copie de l'original n'a pas de filigrane.
export-watermark-project-hint = Le projet de ces photos a son propre filigrane, qui est utilisé à la place.
export-save-to = Enregistrer dans
export-destination = { $destination ->
    [folder] Un dossier
    [library-folders] Dossiers comme dans la Bibliothèque
   *[originals] À côté des originaux
}
export-destination-library-folders-hint = Chaque photo va dans un dossier comme son dossier virtuel, à l'intérieur du dossier choisi. Une photo dans plusieurs dossiers virtuels n'est exportée qu'une fois.
export-destination-originals-hint = Chaque photo va dans le dossier de son original. Les fichiers qui y sont ne sont jamais remplacés.
export-if-file-exists = Si le fichier existe
export-folder = Dossier
export-choose-folder = Choisir…
export-no-folder-chosen = Aucun dossier choisi
export-only-for-project = Uniquement pour ces photos, car leur projet a son propre dossier sur disque.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Pleine résolution
    [long-edge] Grand côté { $pixels } px
    [width] Largeur { $pixels } px
    [height] Hauteur { $pixels } px
   *[percent] { $percent }% de la taille
}
export-own-size-long-edge = Grand côté…
export-own-size-width = Largeur…
export-own-size-height = Hauteur…
export-own-size-percent = Pourcentage…
export-resize-drag-hint-enlarged = Cliquez pour entrer un nombre, ou glissez. Les photos plus petites sont agrandies avec l'IA
export-resize-drag-hint-not-enlarged = Cliquez pour entrer un nombre, ou glissez. Les photos plus petites ne sont pas agrandies

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = En attente
export-state-not-exported = Non exportée
export-state-stopped-hint = L'exportation a été arrêtée
export-state-exporting = Exportation…
export-state-exported = Exportée
export-state-skipped-hint = Le fichier existe : { $path }
export-state-skipped = Ignorée
export-state-failed = Échec
export-status-exported-file = Exporté : { $path }
export-status-skipped-file = Non exporté, le fichier existe : { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Exportation arrêtée
   *[finished] Exportation terminée
} : { $written } exporté(s){ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } ignoré(s)
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } échec
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } non exporté(s)
}
export-progress-photos = { $done } sur { $total }
export-progress-enlarging = { $done } sur { $total }, agrandissement { $percent }%
error-export-failed = Échec de l'exportation : { $technical-details }
error-export-folder-missing = Échec de l'exportation : le dossier { $path } est introuvable. Connectez son lecteur ou choisissez-en un autre
export-status-exporting = { $count ->
    [one] Exportation de { $count } photo…
   *[other] Exportation de { $count } photos…
}
export-stopping = Arrêt…
export-stop = Arrêter l'exportation
export-show = Afficher
export-continue = Continuer l'exportation
export-continue-hint = Exporter le reste avec les mêmes paramètres et noms
export-left-to-export = { $count ->
    [one] { $count } photo restant à exporter
   *[other] { $count } photos restant à exporter
}
error-export-queue-save = Impossible de conserver la file d'exportation : { $technical-details }
export-stopping-after-current = Arrêt après la photo actuelle…
export-cancel-hint = Arrêter après la photo actuelle, ou pendant son agrandissement. Les fichiers déjà exportés restent
export-retry-failed = Réessayer { $count } en échec
export-retry-remaining = Exporter les { $count } restantes
export-retry-hint = Laisse de côté les photos terminées. Utilise les paramètres ci-dessus

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG des paires RAW+JPEG
export-preset-summary-enlarges = Les photos plus petites sont agrandies avec l'IA
export-preset-summary-watermark = Filigrane : { $text }
export-preset-summary-destination = { $destination ->
    [folder] Enregistrer dans : Un dossier
    [library-folders] Enregistrer dans : Dossiers comme dans la Bibliothèque
   *[originals] Enregistrer dans : À côté des originaux
}
export-preset-summary-folder = Dossier : { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Original
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Impression
    [print-jpeg] Impression (JPEG)
    [email] E-mail
   *[dng-archive] DNG (Archive)
}
export-builtin-preset-description = { $preset ->
    [original] Pleine résolution, compression minimale
    [instagram] JPEG 1080px, optimisé pour les réseaux sociaux
    [web] JPEG 2048px pour les galeries web
    [web-webp] WebP 2048px pour les navigateurs modernes
    [print] TIFF 16 bits pleine résolution en Adobe RGB
    [print-jpeg] JPEG pleine résolution q95 en Adobe RGB
    [email] JPEG 1024px pour le partage
   *[dng-archive] Copier le fichier RAW original comme DNG
}
export-presets-title = Préréglages
export-my-presets = Mes préréglages
export-no-presets = Aucun pour l'instant. Choisissez les paramètres à droite et enregistrez-les.
export-save-as-preset = Enregistrer comme préréglage…
export-save-as-preset-hint = Enregistrer les paramètres à droite pour les réutiliser
status-export-preset-deleted = Préréglage d'exportation « { $name } » supprimé
error-export-presets-save = Impossible d'enregistrer les préréglages : { $technical-details }
status-export-preset-saved = Préréglage d'exportation « { $name } » enregistré
export-preset-new-name = Nouveau nom de « { $name } »
export-preset-name-label = Nom du préréglage
export-preset-destination-hover = { $destination ->
    [folder] Un dossier
    [library-folders] Dossiers comme dans la Bibliothèque
   *[originals] À côté des originaux
} : { $folder }
export-preset-include-destination = Inclure l'emplacement d'enregistrement
export-preset-name-taken = Un autre préréglage a ce nom
status-export-preset-renamed = Préréglage d'exportation renommé en « { $name } »
error-export-preset-rename = Impossible de renommer le préréglage : { $technical-details }
export-preset-update = Mettre à jour avec les paramètres actuels
export-preset-rename-menu = Renommer…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Les paramètres ont changé depuis. Cliquez pour réutiliser le préréglage.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] Dans 7 jours
    [month] Dans 30 jours
    [three-months] Dans 90 jours
    [year] Dans un an
   *[date] À une date
}
gallery-visitors-may = Les visiteurs peuvent
gallery-rights = { $rights ->
   *[view] Voir
    [comment] Commenter
    [comment-and-rate] Commenter et évaluer
}
gallery-rights-view-hint = Voir les photos. Personne ne peut les modifier.
gallery-rights-comment-hint = Voir les photos et écrire des commentaires. Personne ne peut les modifier.
gallery-rights-comment-and-rate-hint = Voir les photos, écrire des commentaires et donner des étoiles et des marques de couleur. Personne ne peut les modifier.
gallery-bring-back = Ramener dans Lumenark
gallery-bring-back-comments = Commentaires
gallery-bring-back-comments-disabled = Les visiteurs ne peuvent pas commenter
gallery-bring-back-ratings = Étoiles et couleurs
gallery-bring-back-ratings-disabled = Les visiteurs ne peuvent pas évaluer
gallery-link-ends = Le lien se termine
# The order of year, month, and day must stay.
gallery-date-hint = AAAA-MM-JJ
gallery-date-invalid = Entrez un jour dans le futur, comme 2027-01-31
gallery-publish-heading = { $count ->
    [one] Publier { $count } photo
   *[other] Publier { $count } photos
}
gallery-watermark-value = « { $text } »
gallery-watermark-none = Aucun. Les visiteurs peuvent télécharger les images sans
gallery-publish = Publier
gallery-publish-disabled-hint = Entrez d'abord un nom et la fin du lien
gallery-section = Galerie
gallery-new-gallery = Nouvelle galerie
gallery-name = Nom
gallery-name-hint = Les visiteurs le voient
gallery-send-with = Envoyer avec les photos
gallery-send-with-hint = Tout le reste reste sur cet ordinateur. Cela ne peut pas être changé plus tard.
gallery-metadata-title = Titre
gallery-metadata-caption = Légende
gallery-metadata-capture-time = Date de capture
gallery-metadata-camera = Appareil photo et exposition
gallery-metadata-copyright = Créateur et copyright
gallery-metadata-copyright-hint = À l'intérieur des images. La galerie ne l'affiche pas
gallery-metadata-location = Emplacement
gallery-metadata-location-hint = Les visiteurs peuvent voir où les photos ont été prises
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Les visiteurs peuvent : { $rights ->
    [view] Voir
    [comment] Commenter
   *[comment-and-rate] Commenter et évaluer
}. Le lien se termine le { $end }.
gallery-existing-location-shown = Cette galerie affiche l'emplacement de ses photos.
gallery-existing-location-not-shown = Cette galerie n'affiche pas l'emplacement de ses photos.
gallery-existing-photos-hint = Les photos déjà dans cette galerie reçoivent leur nouvelle image et conservent les commentaires. Les titres et autres métadonnées restent tels qu'ils ont été publiés.
gallery-estimate-now = Vous pouvez continuer à travailler pendant l'envoi des photos.
gallery-estimate-minutes = { $minutes ->
    [one] Cela prend environ une minute si le Hub a la limite habituelle de requêtes. Vous pouvez continuer à travailler et fermer Lumenark. Cela continue au prochain démarrage.
   *[other] Cela prend environ { $minutes } minutes si le Hub a la limite habituelle de requêtes. Vous pouvez continuer à travailler et fermer Lumenark. Cela continue au prochain démarrage.
}
gallery-export-to = Exporter vers
gallery-export-to-choice = { $choice ->
   *[files] Fichiers
    [gallery] Galerie
    [both] Les deux
}
gallery-show-galleries = Afficher les galeries
gallery-pictures = Images de la galerie
gallery-colors-hint = Les couleurs sont en sRGB. Les originaux ne sont jamais envoyés à une galerie.
gallery-status-watermark-location = Le filigrane se trouve dans le module Exportation à droite
error-gallery-edits-save = Les photos n'ont pas été publiées, car les modifications ne peuvent pas être enregistrées : { $technical-details }
gallery-status-connect-hub = Connectez-vous d'abord à un Lumenark Hub
error-gallery-publish = Les photos n'ont pas été publiées : { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} ajoutée(s) à la galerie « { $name } »

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Publication, { $count } photo restante
   *[other] Publication, { $count } photos restantes
}
gallery-state-not-finished = Non terminée
gallery-state-ended = Le lien a été terminé
gallery-state-link-ended-on = Le lien s'est terminé le { $end }
gallery-state-link-works-until = Le lien fonctionne jusqu'au { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } photo
   *[other] { $photos } photos
} · Les visiteurs peuvent : { $rights ->
    [view] Voir
    [comment] Commenter
   *[comment-and-rate] Commenter et évaluer
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Un commentaire ou une évaluation
       *[other] { $feedback } commentaires et évaluations
    }
}
gallery-copy-link = Copier le lien
gallery-open = Ouvrir
gallery-stop-publishing = Arrêter la publication
gallery-continue = Continuer
gallery-change-terms = Modifier…
gallery-change-terms-hint = Ce que les visiteurs peuvent faire et quand le lien se termine
gallery-change-terms-disabled-hint = Possible une fois que le lien existe
gallery-end-link = Terminer le lien…
gallery-give-up = Abandonner…
gallery-hide-photos = Masquer les photos
gallery-photos = Photos
gallery-retry-failed = Réessayer { $count } en échec
gallery-retry-hint = Utilise les modifications actuelles
gallery-take-out = Retirer…
gallery-take-out-disabled-hint = Arrêtez d'abord la publication
gallery-status-ended = La galerie a été terminée. Les visiteurs ne peuvent plus l'ouvrir
error-gallery-store-change = Impossible d'enregistrer un changement de galerie : { $technical-details }
gallery-window-title = Galeries
gallery-no-galleries = Pas encore de galeries.
gallery-no-galleries-hint = Choisissez « Galerie » dans le module Exportation pour publier des photos.
gallery-on-server = Sur { $server }
gallery-other-computers = D'autres ordinateurs
gallery-other-computers-hint = Leurs noms, liens et photos ne sont connus que là-bas.
gallery-share-dates = Créée le { $created }, se termine le { $ends }
gallery-question-end-title = Terminer « { $name } » ?
gallery-question-end-body = Les visiteurs ne peuvent plus ouvrir la galerie. Cela ne peut pas être annulé, mais vous pouvez publier les photos à nouveau avec un nouveau lien.
gallery-question-end-accept = Terminer
gallery-question-end-share-title = Terminer ce lien ?
gallery-question-end-share-body = Les visiteurs ne peuvent plus ouvrir la galerie. Cela ne peut pas être annulé.
gallery-question-end-share-accept = Terminer le lien
gallery-question-take-out-title = Retirer cette photo de la galerie ?
gallery-question-take-out-body = Les visiteurs ne la voient plus. La photo reste dans votre bibliothèque.
gallery-question-take-out-accept = Retirer
gallery-change-title = Modifier la galerie

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = « { $name } » est publié
publishing-notice-not-finished = « { $name } » n'est pas terminé
error-galleries-read = Impossible de lire les galeries : { $technical-details }
error-gallery-read = Impossible de lire une galerie : { $technical-details }
error-publishing-failed = Échec de la publication : { $technical-details }
error-publishing-stop = Impossible d'arrêter la publication : { $technical-details }
error-publishing-pause-backup = Impossible de mettre en pause les galeries de la sauvegarde : { $technical-details }
publishing-stop-hint = Vous pouvez continuer plus tard, sous « Galeries » dans le menu
publishing-progress = { $done } sur { $total }
publishing-continues-in = Continue dans { $seconds } s
publishing-publishing = Publication
publishing-hide-message = Masquer ce message

# Shared shell controls and Settings child pages in this increment.
action-reset = Réinitialiser
action-export = Exporter…
action-import = Importer…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Annuler les modifications dans { $name }
settings-name-label = Nom

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Thème
theme-save-as = Enregistrer sous…
theme-save-as-hint = Enregistrer l'apparence actuelle sous un nom
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Revenir à « { $name } »
theme-update = Mettre à jour
# { $name } is the raw built-in or user theme name.
theme-update-hint = Enregistrer l'apparence actuelle dans « { $name } »
theme-rename = Renommer…
theme-delete-hint = L'apparence actuelle reste
theme-export-hint = Enregistrer l'apparence actuelle comme fichier pour un autre ordinateur
theme-import-hint = Ajouter un thème à partir d'un fichier et l'utiliser
theme-name-hint = Nom
theme-save-anyway = Enregistrer quand même
theme-name-disabled-hint = Choisissez un nom qu'aucun autre thème n'a
theme-faint-warning = ⚠ Certains textes sont trop pâles pour être lus facilement. Voir la liste ci-dessous.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Thème « { $name } » enregistré
# { $name } is the raw new theme name.
status-theme-renamed = Thème renommé en « { $name } »
# { $name } is the raw deleted theme name.
status-theme-deleted = Thème « { $name } » supprimé
error-themes-save = Impossible d'enregistrer les thèmes : { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Exporté vers { $path }
error-theme-export = Impossible d'exporter le thème : { $technical-details }
error-theme-import = Impossible d'importer le thème : { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Thème « { $name } » importé
theme-file-filter = Thèmes
theme-accent-color = Couleur d'accent
theme-choose-color-hint = Choisir n'importe quelle couleur
theme-other-color = Autre
theme-around-photo = Autour de la photo
theme-around-photo-hint = Uniquement du gris, car une teinte changerait votre perception des couleurs
theme-spacing = Espacement
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Confortable
   *[compact] Compact
}
theme-text-size = Taille du texte
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Ou appuyez sur { $key } avec +, − ou 0
theme-legibility = Lisibilité
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } pour 1
theme-contrast-good = Bon
theme-contrast-too-faint = ⚠ Trop pâle
theme-contrast-minimum = Le contraste devrait être d'au moins 4,5 pour 1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Orange
    [yellow] Jaune
    [green] Vert
    [teal] Sarcelle
    [blue] Bleu
    [violet] Violet
   *[pink] Rose
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Noir
    [near-black] Quasi noir
    [dark-gray] Gris foncé
    [middle-gray] Gris moyen
    [light-gray] Gris clair
   *[white] Blanc
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Texte sur les panneaux
    [secondary-text-on-panels] Texte secondaire sur les panneaux
    [accent-on-panels] Couleur d'accent sur les panneaux
   *[text-on-accent] Texte sur la couleur d'accent
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Champs pour les informations qui n'ont pas d'autre place, comme un client ou un numéro de mission. Remplissez-les à côté des photos dans la Bibliothèque. Ils font aussi partie des fichiers annexes XMP et des exportations avec toutes les métadonnées.
custom-fields-library-unavailable = La bibliothèque n'est pas disponible.
custom-field-new-name-hint = Nom d'un nouveau champ
custom-field-delete-hint = Supprimer ce champ
custom-field-delete-disabled-hint = Des photos ou modèles utilisent ce champ, ou l'ont déjà utilisé. Vous pouvez seulement le renommer.
custom-field-not-used = Non utilisé
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Non utilisé, de { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}, de { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Champ personnalisé introuvable dans le catalogue : { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Le champ personnalisé est encore utilisé par des valeurs ou modèles : { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Modèle de métadonnées personnalisé introuvable dans le catalogue : { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Le nom de métadonnées personnalisé { $name } est déjà utilisé ici
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Métadonnées personnalisées invalides : { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Textes qui sont souvent les mêmes, comme ceux pour un client. Utilisez un modèle à côté des photos dans la Bibliothèque, ou lors de l'importation de photos. Il ne remplace jamais une valeur.
custom-templates-add-field-first = Ajoutez d'abord un champ personnalisé.
custom-template-name-hint = Client X
custom-template-value-hint = Non rempli
custom-template-save = Enregistrer le modèle
custom-template-save-disabled-hint = Entrez un nom et un texte pour au moins un champ
custom-template-edit = Modifier…
custom-template-edit-hint = Modifier ce modèle. Les photos conservent leurs valeurs
custom-template-delete-hint = Supprimer ce modèle. Les photos conservent leurs valeurs
custom-template-new = Nouveau modèle…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Le nom d'affichage avec lequel les nouveaux commentaires sont signés. Le changer ne modifie pas les commentaires existants. Le nom est local à cet utilisateur et cet ordinateur ; les profils de paramètres et les fichiers de profil exportés ne le contiennent pas. Si vous connectez un Lumenark Hub, les autres voient ce nom là-bas.
collaboration-name-title = Nom pour les nouveaux commentaires
collaboration-save-name = Enregistrer le nom
collaboration-reset-os-name = Réinitialiser au nom du système
collaboration-reset-os-name-hint = Utiliser à nouveau le nom du compte utilisateur de cet ordinateur
status-collaboration-name-os = Le nom est à nouveau le nom du compte du système
status-collaboration-name-saved = Le nom de collaboration est enregistré
collaboration-name-error-empty = Commentaire invalide : l'auteur d'un commentaire ne peut pas être vide
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Commentaire invalide : l'auteur d'un commentaire ne peut pas dépasser { $max } caractères
collaboration-name-error-control = Commentaire invalide : l'auteur d'un commentaire contient un caractère de contrôle non pris en charge

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Annuler
    [redo] Rétablir
    [copy-adjustments] Copier les réglages
    [paste-adjustments] Coller les réglages
    [new-layer] Nouveau calque
    [group-layers] Grouper les calques
    [ungroup-layers] Dissocier les calques
    [duplicate-layer] Dupliquer le calque
    [toggle-layer] Afficher ou masquer le calque
    [brush-size-down] Taille de pinceau diminuée
    [brush-size-up] Taille de pinceau augmentée
    [previous-photo] Photo précédente
    [next-photo] Photo suivante
    [show-before] Afficher avant
    [toggle-compare] Comparer avant et après
    [toggle-filmstrip] Pellicule
    [toggle-mask-overlay] Superposition de masque
    [toggle-focus-points] Points de mise au point
    [show-camera-jpeg] JPEG de l'appareil photo
    [toggle-focus-mode] Mode focus
    [toggle-second-window] Deuxième fenêtre
    [tool-cursor] Outil curseur
    [tool-crop] Outil recadrage
    [tool-brush] Outil pinceau
    [tool-dodge-burn] Densité+ et densité-
    [tool-repair] Outil réparation
    [tool-grey] Choisir le gris neutre
    [show-grid] Grille
    [show-loupe] Loupe
    [compare-photos] Comparer deux photos
    [select-all] Sélectionner toutes les photos
    [open-photo] Ouvrir une photo
    [rating-0] Évaluation : aucune étoile
    [rating-1] Évaluation : 1 étoile
    [rating-2] Évaluation : 2 étoiles
    [rating-3] Évaluation : 3 étoiles
    [rating-4] Évaluation : 4 étoiles
    [rating-5] Évaluation : 5 étoiles
    [flag-pick] Drapeau : sélectionner
    [flag-reject] Drapeau : rejeter
    [flag-none] Drapeau : aucun
    [label-red] Étiquette : rouge
    [label-orange] Étiquette : orange
    [label-yellow] Étiquette : jaune
    [label-green] Étiquette : vert
    [label-blue] Étiquette : bleu
    [label-purple] Étiquette : violet
    [label-magenta] Étiquette : magenta
    [capture] Prendre une photo avec l'appareil photo
    [delete] Supprimer (calque, réparation ou photo)
    [cancel] Annuler ou fermer
    [import] Importer des photos
    [export] Exporter des photos
   *[settings] Paramètres
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Général
    [library] Bibliothèque
    [rating-flags-labels] Évaluation, drapeaux et étiquettes
    [edit] Modifier
    [tools] Outils
    [layers] Calques
   *[view] Vue
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] dans la Bibliothèque
    [develop] dans Développement
   *[everywhere] { "" }
}
shortcut-search = Rechercher
shortcut-reset-all = Tout réinitialiser
shortcut-export-hint = Enregistrer les raccourcis comme fichier pour un autre ordinateur
shortcut-same-key-hint = La même touche peut faire des choses différentes dans la Bibliothèque et dans Développement.
shortcut-nothing-found = Rien trouvé
shortcut-press-key = Appuyez sur une touche…
shortcut-no-key = Aucune touche
shortcut-no-binding = Aucune
shortcut-choose-key-hint = Cliquez pour choisir une autre touche
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Également utilisé pour { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } est déjà utilisé pour { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Ensuite, il n'y a pas de touche pour { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = L'utiliser pour « { $action } »
shortcut-choose-another-key = Choisir une autre touche
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = « { $name } »
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = « { $first } » et « { $second } »
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = « { $first } » et { $rest }
shortcut-file-filter = Raccourcis clavier
# { $path } is the raw export destination.
status-shortcuts-exported = Exporté vers { $path }
error-shortcuts-export = Impossible d'exporter les raccourcis : { $technical-details }
status-shortcuts-imported = Raccourcis importés
error-shortcuts-import = Impossible d'importer les raccourcis : { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Automatique
settings-screen-colors-hint = Les couleurs que votre écran peut afficher
settings-screen-colors-profile-button = Profil…
settings-screen-colors-profile-hint = Utiliser le profil d'un écran calibré (fichier ICC)
settings-screen-colors-each-screen = Chaque écran a son propre choix. Pour un autre, déplacez d'abord la fenêtre de Lumenark là-bas.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS convertit les couleurs pour chacun de vos écrans, donc il n'y a rien à choisir. Il les obtient en Display P3, qui contient plus de couleurs que sRGB.
    [from-srgb-macos] macOS convertit les couleurs pour chacun de vos écrans, donc il n'y a rien à choisir.
    [from-srgb] HDR ou la gestion automatique des couleurs est activée pour cet écran, donc Windows convertit les couleurs. Votre propre choix est réutilisé quand les deux sont désactivés.
    [own-choice] C'est votre propre choix, quel que soit le réglage du système.
    [probably-from-srgb] Votre bureau convertit les couleurs pour l'écran et attend du sRGB. Ne choisissez autre chose que si vous savez que le vôtre ne le fait pas.
    [no-profile] Aucun profil de couleur n'est défini pour cet écran dans le système, donc sRGB est utilisé.
    [unusable] Le profil de couleur défini dans le système ne peut pas être utilisé, donc sRGB est utilisé.
   *[system-profile] Le profil de couleur défini pour cet écran dans le système est utilisé.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Afficher les hautes lumières plus claires que le blanc
screens-hdr-problem = { $kind ->
    [no-brighter] Cet écran n'affiche rien de plus clair que le blanc.
    [off-windows] Cet écran n'a pas de HDR, ou il est désactivé dans les paramètres de Windows, sous Système > Affichage.
    [needs-wayland] Sous Linux, cela nécessite un bureau avec Wayland, par exemple GNOME 48 ou KDE Plasma 6.3 et ultérieurs.
    [desktop-unsupported] Votre bureau ne prend pas cela en charge. Il nécessite GNOME 48 ou KDE Plasma 6.3 et ultérieurs.
    [driver-too-old] HDR est désactivé pour cet écran, ou le pilote de la carte graphique est trop ancien. Il nécessite Mesa 25.1 et ultérieur, ou un pilote récent de NVIDIA.
   *[off-system] HDR est désactivé dans les paramètres du système, sous Affichages, ou l'écran n'en a pas.
}
screens-hdr-peak-label = Hautes lumières les plus claires de l'écran
screens-hdr-peak-unknown = Inconnu
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Votre bureau ne le dit pas. C'est dans les données techniques de l'écran, par exemple 600 pour DisplayHDR 600.
screens-hdr-headroom-note = Les hautes lumières sont jusqu'à { $headroom } fois plus claires que le blanc. Les épreuves écran, miniatures et fichiers pour écrans ordinaires n'ont pas de hautes lumières plus claires.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Le profil de couleur de l'écran ne peut pas être utilisé : { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Là où le bureau le place
screens-second-screen-missing = { $screen }, non connecté
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = La fenêtre remplit cet écran à son ouverture
status-second-screen-disconnected = L'écran de la deuxième fenêtre a été déconnecté

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Afficher la photo dans une fenêtre pour un autre écran
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Deuxième fenêtre – Lumenark
error-second-window-update = Impossible de mettre à jour la deuxième fenêtre : { $technical-details }
screens-second-window-full-screen-hint = Sans cadre
screens-second-window-full-screen = Plein écran
screens-second-window-leave-full-screen = Quitter le plein écran

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Rien
    [size] Taille
    [strength] Force
   *[both] Taille et force
}
pen-pressure-use-hint = Ce que le fait d'appuyer plus fort sur le stylet change. Les traits terminés restent tels quels.
pen-settings-brush-title = Pinceau
pen-settings-pressure-changes = La pression change
pen-settings-feel = Sensation
pen-settings-feel-soft = Souple
pen-settings-feel-firm = Ferme
pen-settings-feel-hint = À quel point vous devez appuyer. Double-cliquez pour le milieu.
pen-settings-smallest-size = Plus petite taille
pen-settings-smallest-size-hint = Taille du pinceau avec une pression très légère
pen-settings-smallest-size-disabled = La pression ne change pas la taille
pen-settings-smallest-strength = Plus petite force
pen-settings-smallest-strength-hint = Force du pinceau avec une pression très légère
pen-settings-smallest-strength-disabled = La pression ne change pas la force
pen-settings-smooth-strokes = Lisser les traits
pen-settings-smooth-strokes-hint = Uniformise une main qui tremble. La ligne suit le stylet plus tard.
pen-settings-try-title = Essayer le stylet
pen-settings-second-window-title = Deuxième fenêtre
pen-settings-touch-title = Tactile
pen-settings-fingers-move = Les doigts déplacent et zooment la photo
pen-settings-fingers-move-hint = Sinon, ils peignent. La paume est ignorée pendant l'utilisation d'un stylet.
pen-settings-found-tablets-title = Tablettes trouvées
pen-settings-tablet-keys-title = Touches et molette de la tablette

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Aucune tablette trouvée. Les stylets fonctionnent comme une souris sous Windows ; la pression nécessite « Windows Ink » dans le pilote de la tablette.
    [macos] Aucune tablette trouvée. Sous macOS, Lumenark ne peut pas encore lire les stylets ; ils fonctionnent comme une souris.
   *[other] Aucune tablette trouvée. Sous Wayland, le bureau doit prendre en charge le protocole de tablette. Sous X11, les stylets fonctionnent comme une souris. Si le bureau n'affiche aucune tablette dans ses paramètres, le pilote peut présenter le stylet comme une souris.
}
pen-device-capabilities = { $capabilities ->
    [none] aucune capacité signalée
    [pressure] pression
    [tilt] inclinaison
    [eraser] gomme
    [pressure-tilt] pression, inclinaison
    [pressure-eraser] pression, gomme
    [tilt-eraser] inclinaison, gomme
   *[pressure-tilt-eraser] pression, inclinaison, gomme
}
pen-now-label = Stylet maintenant :
pen-now-away = absent
pen-now-tip = pointe
pen-now-eraser = gomme
pen-button-name = { $button ->
    [tip] Pointe
    [lower] Bouton inférieur
   *[upper] Bouton supérieur
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Dessinez ici. Aucune photo ne change.
pen-trial-clear = Effacer
pen-trial-pressure = Pression { $percent } %
pen-trial-no-pressure = Aucune pression trouvée
pen-no-pressure-help = { $platform ->
    [windows] C'était une souris, ou un stylet sans pression. Pour un stylet, activez « Windows Ink » dans les paramètres du pilote de la tablette.
    [macos] Sous macOS, Lumenark ne peut pas encore lire la pression des stylets.
   *[other] C'était une souris, ou un stylet sans pression. Lumenark lit la pression sous Wayland, pas encore sous X11. Si le bureau n'affiche aucune tablette dans ses paramètres, le pilote peut présenter le stylet comme une souris.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Quand un stylet y est utilisé
    [always] Toujours
   *[never] Jamais
}
pen-tablet-move-photo-hint = Déplacer la photo
pen-tablet-brush-hint = Peindre le masque du calque
pen-tablet-erase-hint = Effacer du masque
pen-tablet-slider-size = Taille
pen-tablet-slider-strength = Force
pen-tablet-mask-hint = Colorer le masque du calque sélectionné en rouge

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Affiche la même photo, pour une tablette avec un écran ou n'importe quel autre. Le bureau doit étendre l'écran principal, pas le dupliquer.
pen-second-window-screen = Écran
pen-second-window-tools = Outils
pen-second-window-tools-hint = Pinceau, gomme et réparation dans la deuxième fenêtre
pen-second-window-side-label = Côté des outils
pen-second-window-side-left = Gauche
pen-second-window-side-right = Droite
pen-second-window-open-with-app = L'ouvrir avec l'application si l'écran est connecté
pen-second-window-open-with-app-disabled = Choisissez d'abord un écran
pen-second-window-show-pen = Afficher aussi le stylet dans la fenêtre principale
pen-second-window-main-follows = La fenêtre principale affiche la même partie de la photo
pen-second-window-main-follows-hint = Zoomer et déplacer dans la deuxième fenêtre fait de même dans la principale
pen-second-window-close = Fermer la deuxième fenêtre
pen-second-window-open = Ouvrir la deuxième fenêtre

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Rien
    [brush-size] Taille du pinceau
    [brush-strength] Force du pinceau
    [zoom] Zoom
    [photos] Photo suivante et précédente
   *[history] Rétablir et annuler
}
pen-no-keys-help = { $platform ->
    [linux] Le bureau ne signale aucune touche ni molette. Il le fait sous Wayland pour les tablettes qu'il connaît, tant qu'elles n'ont pas d'autre usage dans ses paramètres. Si un pilote envoie des raccourcis clavier pour elles, choisissez-les dans le pilote et recherchez-les ou modifiez-les ici :
   *[other] Sur ce système, le pilote de la tablette envoie des raccourcis clavier pour ses touches et sa molette. Choisissez-les dans le pilote et recherchez-les ou modifiez-les ici :
}
pen-tablet-keys-shortcuts-button = Raccourcis…
pen-tablet-keys-hint = Appuyez sur une touche ou tournez la molette pour la trouver ici. En attendant, elles ne font rien d'autre.
pen-tablet-fallback-name = Tablette
pen-dial-kind-name = { $kind ->
    [dial] Molette
    [ring] Anneau
   *[strip] Bande
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Molette { $number }
    [ring] Anneau { $number }
   *[strip] Bande { $number }
}
pen-key-name = Touche { $number }
pen-key-action-nothing = Rien

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Débruitage
    [sharpen] Accentuation
    [super-resolution] Super Résolution
    [subject-masking] Masquage de sujet
    [sky-masking] Masquage de ciel
    [background-masking] Masquage d'arrière-plan
    [auto-tagging] Étiquetage automatique
    [culling-assist] Assistant de tri
    [content-aware-remove] Suppression contextuelle
    [natural-language-edit] Modification en langage naturel
   *[other] { $capability }
}
ai-feature-suggest-keywords = Suggérer des mots-clés
ai-provider-choice = { $provider ->
    [ollama-local] Avec Ollama
    [mistral-cloud] Avec Mistral AI ☁
    [claude-cloud] Avec Anthropic Claude ☁
    [openai-compatible] Avec un autre serveur (compatible OpenAI) ☁
   *[other] { $provider }
}
ai-provider-off = Désactivé
ai-settings-empty-hint = Les mots-clés suggérés sont ajoutés avec « Suggérer des mots-clés » dans la Bibliothèque.
ai-introduction-ollama = Ollama est une application gratuite qui exécute des modèles d'IA sur votre ordinateur. Installez-la depuis ollama.com, puis un modèle qui peut voir des photos, comme llava.
ai-introduction-mistral = Vous avez besoin d'un compte chez Mistral AI, une entreprise en France, et d'une clé API de console.mistral.ai. Mistral AI peut vous facturer pour chaque photo.
ai-introduction-anthropic = Vous avez besoin d'un compte chez Anthropic, une entreprise aux États-Unis, et d'une clé API de platform.claude.com. Anthropic vous facture pour chaque photo. Le modèle claude-haiku-5-5 coûte beaucoup moins cher que celui par défaut.
ai-introduction-openai-compatible = OpenAI et beaucoup d'autres fournisseurs, ainsi que des programmes pour votre propre ordinateur comme LM Studio. La plupart des fournisseurs nécessitent une clé API et vous facturent pour chaque photo.
ai-settings-address = Adresse
ai-settings-model = Modèle
ai-settings-endpoint-hint = Comme https://api.openai.com/v1
ai-settings-model-hint = Un modèle qui peut voir des photos
ai-permission-local = Les photos restent sur cet ordinateur.
ai-permission-remote = ☁ Les photos sont envoyées à { $server }
ai-permission-explanation = Uniquement quand vous demandez des mots-clés, ou un assistant que vous autorisez ci-dessous. Ce sont des copies réduites sans emplacement ni autres métadonnées. Le fournisseur décide combien de temps il les conserve.
ai-permission-allow = Autoriser l'envoi de photos là-bas
ai-permission-assistants = Les assistants peuvent aussi y envoyer des photos
ai-permission-assistants-hint = Pour les assistants que vous avez connectés sous Assistants. Ils choisissent les photos et le fournisseur peut vous facturer pour chacune
ai-api-key-label = Clé API
ai-api-key-temporary = ✔ Conservée jusqu'à la fermeture de Lumenark
ai-api-key-keychain = ✔ Dans le trousseau de cet ordinateur
ai-api-key-remove = Retirer la clé
ai-api-key-save = Enregistrer la clé
ai-check-connection = Vérifier la connexion
ai-check-no-photo-hint = N'envoie aucune photo
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Prêt à utiliser le modèle { $model }
    [reachable-unknown] { $provider } est accessible, mais ne dit pas s'il a { $model }
    [model-missing] { $provider } n'a pas le modèle { $model }
    [model-cannot-see] Le modèle { $model } ne peut pas voir les photos
    [ollama-status] Ollama a renvoyé le statut { $status }
    [ollama-missing] Ollama n'a pas le modèle { $model }. Installez-le avec : ollama pull { $model }{"\u000A"}Modèles installés : { $installed-kind ->
        [none] aucun
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Choisissez d'abord comment suggérer des mots-clés dans les paramètres
ai-allow-photos-first = Autorisez d'abord l'envoi de photos au fournisseur dans les paramètres
ai-no-catalog-open = Aucun catalogue ouvert
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Les mots-clés ne peuvent pas être suggérés : { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = La clé API n'a pas pu être supprimée du trousseau : { $kind ->
    [missing] La clé API n'est pas sur cet ordinateur. Entrez-la à nouveau dans les paramètres
    [locked] Le trousseau de cet ordinateur est verrouillé ou non disponible
    [not-working] Le trousseau de cet ordinateur ne fonctionne pas
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Entrez d'abord l'adresse
ai-config-invalid-address = Ce n'est pas une adresse
ai-config-invalid-endpoint = { $endpoint } n'est pas une adresse
ai-config-enter-model = Entrez le nom d'un modèle qui peut voir des photos
ai-config-invalid-model = Ce n'est pas le nom d'un modèle
ai-config-enter-api-key = Entrez d'abord votre clé API
ai-config-insecure-api-key-address = L'adresse doit commencer par https://, sinon d'autres pourraient lire la clé API
ai-config-invalid-api-key-characters = La clé API contient des caractères invalides
ai-config-provider-not-set-up = Le fournisseur { $provider } n'est pas configuré
ai-keychain-missing = La clé API n'est pas sur cet ordinateur. Entrez-la à nouveau dans les paramètres
ai-keychain-locked = Le trousseau de cet ordinateur est verrouillé ou non disponible
ai-keychain-not-working = Le trousseau de cet ordinateur ne fonctionne pas
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Il n'y a pas de photo
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } n'a pas répondu à temps
    [unreachable] { $server } est inaccessible. Vérifiez l'adresse et la connexion internet
    [too-much-data] { $server } a envoyé trop de données
    [no-usable-answer] { $provider } n'a envoyé aucune réponse utilisable
    [declined] { $provider } a refusé cette photo
    [key-required] { $provider } nécessite une clé API. Entrez-la dans les paramètres
    [key-rejected] { $provider } n'accepte pas la clé API. Vérifiez-la dans les paramètres
    [no-credit] Votre compte chez { $provider } n'a pas de crédit{ $detail-kind ->
        [none] { "" }
       *[present] { " : " }{ $technical-details }
    }
    [not-allowed] { $provider } ne l'autorise pas avec votre clé API{ $detail-kind ->
        [none] { "" }
       *[present] { " : " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } n'a pas le modèle { $model }, ou l'adresse est incorrecte{ $detail-kind ->
        [none] { "" }
       *[present] { " : " }{ $technical-details }
    }
    [too-many-requests] { $provider } a reçu trop de requêtes, ou votre crédit est épuisé{ $detail-kind ->
        [none] { "" }
       *[present] { " : " }{ $technical-details }
    }
    [moved] { $provider } a déménagé. Entrez sa nouvelle adresse dans les paramètres
    [server-problem] { $provider } a un problème en ce moment ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { " : " }{ $technical-details }
    }
    [rejected-photo] { $provider } a rejeté la photo ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { " : " }{ $technical-details }
    }
    [ollama-health-unreachable] Impossible d'atteindre Ollama à { $endpoint }. Installez-le depuis ollama.com et démarrez-le
    [ollama-health-invalid-response] Réponse invalide d'Ollama : { $technical-details }
    [ollama-generate-unreachable] Impossible d'atteindre Ollama à { $endpoint } : { $technical-details }. `ollama serve` est-il en cours d'exécution ?
    [ollama-model-missing] Erreur Ollama { $status } : { $technical-details }
    [ollama-provider-status] Erreur Ollama { $status } : { $technical-details }
    [ollama-invalid-json] JSON invalide d'Ollama : { $technical-details }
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
ai-error-unsupported-capability = le fournisseur '{ $provider }' ne prend pas en charge la capacité { $capability ->
    [denoise] Débruitage
    [sharpen] Accentuation
    [super-resolution] Super Résolution
    [subject-masking] Masquage de sujet
    [sky-masking] Masquage de ciel
    [background-masking] Masquage d'arrière-plan
    [auto-tagging] Étiquetage automatique
    [culling-assist] Assistant de tri
    [content-aware-remove] Suppression contextuelle
    [natural-language-edit] Modification en langage naturel
   *[other] { $capability }
}
ai-error-no-keywords = La réponse n'a pas de mots-clés
ai-error-cancelled = opération annulée
ai-error-no-provider = aucun fournisseur assigné pour la capacité { $capability ->
    [denoise] Débruitage
    [sharpen] Accentuation
    [super-resolution] Super Résolution
    [subject-masking] Masquage de sujet
    [sky-masking] Masquage de ciel
    [background-masking] Masquage d'arrière-plan
    [auto-tagging] Étiquetage automatique
    [culling-assist] Assistant de tri
    [content-aware-remove] Suppression contextuelle
    [natural-language-edit] Modification en langage naturel
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Attendez les autres photos, ou arrêtez la recherche de mots-clés
ai-keyword-start = Recherche de mots-clés pour { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} avec { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Aucun mot-clé n'a été ajouté
   *[nonzero] Mots-clés ajoutés à { $tagged ->
        [one] { $tagged } photo
       *[other] { $tagged } photos
    }
}{ $stopped-kind ->
    [stopped] , et arrêté avant que toutes les { $total } soient terminées
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } photo a échoué
       *[other] { $failed } photos ont échoué
    } : { $problem }
}
ai-keyword-progress-hint = Recherche de mots-clés avec { $provider }
ai-keyword-progress-count = { $done } sur { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Les photos sont envoyées à { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Modifications par les assistants
assistant-log-description = Ce que les assistants ont fait dans cette bibliothèque, le plus récent en premier. Les modifications d'une photo peuvent être annulées dans Développement.
assistant-log-read-error = Impossible de lire les modifications : { $technical-details }
assistant-log-empty = Les assistants n'ont encore rien modifié
assistant-log-only-last = Seuls les { $count } derniers sont affichés.
assistant-log-title = { $tool ->
    [rating] Évaluation
    [color-label] Étiquette de couleur
    [flag] Drapeau
    [keywords] Mots-clés
    [new-folder] Nouveau dossier
    [custom-fields] Champs personnalisés
    [preset] Préréglage
    [new-layer] Nouveau calque
    [layer] Calque
    [import-started] Importation démarrée
    [import-stopped] Importation arrêtée
    [import-ended] Importation terminée
    [asked-for-keywords] Mots-clés demandés
    [ai-keywords] Mots-clés IA
    [ai-denoise] Réduction du bruit IA
    [server-settings] Paramètres du serveur
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Évaluation : { $value }
    [color-label] Étiquette de couleur : { $value }
    [flag] Drapeau : { $value }
    [keywords] Mots-clés : { $value }
    [new-folder] Nouveau dossier : { $value }
    [preset] Préréglage : { $value }
    [new-layer] Nouveau calque : { $value }
    [layer] Calque : { $value }
    [import-started] Importation démarrée : { $value }
    [import-ended] Importation terminée : { $value }
    [asked-for-keywords] Mots-clés demandés : { $value }
    [ai-keywords] Mots-clés IA : { $value }
    [ai-denoise] Réduction du bruit IA : { $value }
   *[other] { $tool } : { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Pas encore terminé
    [partial] Seulement une partie a fonctionné
    [error] Échec
    [rejected] Refusé, rien n'a changé
    [unknown] Interrompu, cela a peut-être changé quelque chose
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } photo ou plus
   *[other] { $count } photos ou plus
}
assistant-log-show = Afficher
assistant-log-show-hint = Sélectionner ces photos dans la Bibliothèque
assistant-log-disabled-import = Terminez d'abord l'importation ou la comparaison
assistant-log-disabled-missing = La bibliothèque n'a plus ces photos
assistant-log-no-photos = Aucune photo
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Un serveur que vous ou quelqu'un que vous connaissez exécute, pour les galeries et projets partagés. Lumenark fonctionne entièrement sans lui.
hub-settings-toggle = Utiliser un Lumenark Hub
hub-status-waiting = En attente du Hub…
hub-field-server = Serveur
hub-field-port = Port
hub-address-https-hint = Lumenark se connecte avec HTTPS. Laissez le port vide si vous ne le connaissez pas.
hub-button-connect = Connecter
hub-setup-found = ✔ Hub { $version } trouvé. Comment voulez-vous connecter cet ordinateur ?
hub-setup-kind-first = Le Hub est nouveau
hub-setup-kind-add = J'ai un autre ordinateur
hub-setup-kind-join = J'ai été invité
hub-setup-kind-recover = J'ai perdu mes ordinateurs
hub-setup-desc-first = Ceci devient le premier ordinateur du Hub. Vous recevez un code de récupération que vous devez conserver dans un endroit sûr.
hub-setup-desc-add = Ouvrez cette page sur un ordinateur déjà connecté, choisissez « Ajouter un ordinateur » et entrez le code ici. Cet ordinateur reçoit alors tous vos droits.
hub-setup-desc-join = Entrez le code que quelqu'un vous a donné pour son projet. Les codes fonctionnent une fois et pendant 15 minutes.
hub-setup-desc-recover = Entrez votre code de récupération. Tous vos autres ordinateurs perdent leur accès. Le code ne fonctionne qu'une fois et vous en recevez un nouveau.
hub-field-recovery-code = Code de récupération
hub-field-code = Code
hub-field-computer-name = Nom de cet ordinateur
hub-field-your-name = Votre nom
hub-field-your-name-hint = Les autres le voient
hub-button-set-up = Configurer le Hub
hub-button-connect-computer = Connecter cet ordinateur
hub-button-join-project = Rejoindre le projet
hub-button-recover = Récupérer l'accès
hub-connected-server = Serveur : { $server }
hub-button-change-server = Modifier…
hub-status-connected = ✔ Connecté, version { $version }
hub-guest-description = Ce Hub appartient à quelqu'un d'autre. Vous pouvez participer à ses projets, mais pas partager les vôtres ni publier de galeries.
hub-computers-guest = Vos ordinateurs avec accès :
hub-computers-owner = Ordinateurs avec accès :
hub-computer-since = depuis { $date }
hub-computer-this = Cet ordinateur
hub-warning-lost-code = Vous n'avez pas de code de récupération qui fonctionne, car la réponse du Hub avec celui-ci a été perdue. Créez-en un nouveau pour ne pas perdre votre accès.
hub-button-add-computer = Ajouter un ordinateur
hub-button-add-computer-hint = Pour une autre personne, partagez un projet et invitez-la là-bas
hub-button-new-recovery-code = Nouveau code de récupération…
hub-button-new-recovery-code-hint = Si vous ne trouvez pas le vôtre, ou si quelqu'un d'autre l'a vu
hub-button-disconnect = Déconnecter cet ordinateur
hub-button-disconnect-local = Déconnecter sans prévenir le Hub
hub-button-disconnect-local-hint = Supprime la clé de cet ordinateur. Le Hub liste encore l'ordinateur jusqu'à ce que vous le retiriez sur un autre
hub-pairing-code-label = Entrez ce code sur l'autre ordinateur :
hub-pairing-code-expiry = Il fonctionne une fois et pendant encore { $minutes } minutes.
hub-pairing-code-warning = Uniquement pour vos propres ordinateurs : quiconque a ce code reçoit tous vos droits.
hub-question-remove-title = Retirer « { $name } » ?
hub-question-remove-text = Il perd immédiatement son accès au Hub. Ses photos et modifications restent sur lui.
hub-question-disconnect-title = Déconnecter cet ordinateur ?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Cet ordinateur perd son accès au Hub. Vos photos et modifications restent ici.{ $only-kind ->
    [only] { " " }C'est le seul ordinateur avec accès, donc vous ne pouvez revenir qu'avec le code de récupération.
   *[other] { "" }
}
hub-question-change-server-title = Changer de serveur ?
hub-question-change-server-text = Un autre serveur nécessite sa propre configuration et les projets partagés cessent de se synchroniser. Cet ordinateur conserve son accès à l'actuel. Si vous ne le voulez pas, déconnectez-le d'abord.
hub-question-new-recovery-code-title = Créer un nouveau code de récupération ?
hub-question-new-recovery-code-text = Celui que vous avez maintenant cesse immédiatement de fonctionner. Tous les ordinateurs conservent leur accès.
hub-button-disconnect-confirm = Déconnecter
hub-button-create-confirm = Créer
hub-recovery-code-title = Enregistrez votre code de récupération
hub-recovery-code-description = Si vous perdez un jour tous vos ordinateurs, ce code est le seul moyen de revenir à votre Hub. Les précédents ne fonctionnent plus. Il n'est plus affiché et Lumenark ne le stocke pas.
hub-recovery-code-saved-toggle = J'ai enregistré le code dans un endroit sûr
hub-button-done = Terminé
hub-status-disconnected = Cet ordinateur est déconnecté du Hub
hub-status-disconnected-removal = Déconnecté. Retirez aussi cet ordinateur de la liste sur un autre
hub-status-connected-success = Cet ordinateur est connecté au Hub
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Cela a peut-être quand même fonctionné, donc réessayez
hub-problem-name-not-saved = Le Hub n'a pas reçu votre nom. Enregistrez-le à nouveau. { $problem }
hub-problem-key-refused-access-lost = Le Hub n'accepte plus la clé de cet ordinateur. Connectez-le à nouveau. Vos photos et modifications sont toujours ici

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Entrez l'adresse du serveur
    [invalid] « { $server } » n'est pas l'adresse d'un serveur
    [has-credentials] L'adresse ne doit pas contenir de nom d'utilisateur ni de mot de passe
    [has-extra] Entrez uniquement le serveur, comme { $host }, sans ce qui vient après
    [needs-https] Lumenark ne se connecte qu'avec HTTPS, sinon d'autres sur le réseau pourraient lire la clé. Le Hub nécessite un certificat
    [invalid-port] Le port doit être entre 1 et 65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } a terminé la connexion
    [certificate] Cet ordinateur ne fait pas confiance au certificat de { $server }. Installez le certificat dans le système d'exploitation ou vérifiez l'adresse
    [timeout] { $server } n'a pas répondu à temps
    [unreachable] { $server } est inaccessible. Vérifiez l'adresse et la connexion
   *[raw] { $technical-details }
}
hub-error-not-a-hub = Il n'y a pas de Lumenark Hub à { $server }. Vérifiez l'adresse et le port
hub-error-hub-is-newer = Ce Hub est trop récent pour cette version de Lumenark. Mettez à jour Lumenark (Hub { $version })
hub-error-hub-is-older = Ce Hub est trop ancien pour cette version de Lumenark. Mettez à jour le Hub (Hub { $version })
hub-error-key-refused = Le Hub n'accepte plus la clé de cet ordinateur. Connectez-le à nouveau
hub-error-already-set-up = Ce Hub est déjà configuré. Ajoutez cet ordinateur avec un code d'un ordinateur connecté
hub-error-invalid-code = Le code est incorrect, a été utilisé ou a expiré. Demandez-en un nouveau
hub-error-not-allowed = Vous n'avez pas la permission de faire cela. Demandez au propriétaire du Hub
hub-error-needs-https = Le Hub n'accepte pas les connexions sans HTTPS
hub-error-busy = Le Hub a reçu trop de requêtes. Réessayez dans { $seconds } secondes
hub-error-not-found = Le Hub n'a plus cela
hub-error-access-ended = Vous n'avez plus accès à ce projet
hub-error-not-ready = Le fichier n'est pas encore dans le Hub
hub-error-too-large = Le Hub n'accepte pas les fichiers de cette taille
hub-error-refused = Le Hub n'a pas pu faire cela : { $technical-details }
hub-error-hub = Le Hub a un problème : { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Les plugins ajoutent des effets que vous utilisez comme calques. Ils ne peuvent pas lire vos fichiers ni utiliser le réseau.
plugin-install = Installer…
plugin-install-hint = Choisissez un fichier .wasm
plugin-none-installed = Aucun plugin n'est installé.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name } : { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Plugin « { $name } » installé
plugin-status-updated = Plugin « { $name } » mis à jour
plugin-effect-menu = Effet
plugin-effect-menu-empty = Les effets viennent des plugins
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Cet effet ne fonctionne pas : { $technical-details }. La photo est affichée sans lui. Pour exporter la photo, masquez ce calque.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Impossible de modifier l'effet : { $technical-details }
plugin-enabled-hint = Si le plugin peut être utilisé
plugin-remove-confirmation = Les photos avec cet effet sont alors affichées sans lui. Elles ne peuvent être exportées que si le calque est masqué.
plugin-remove-confirm = Retirer le plugin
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
plugin-file-filter = Plugins
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = Le plugin ne peut pas être utilisé : ce n'est pas un plugin pour Lumenark
plugin-error-manifest = Le plugin ne peut pas être utilisé : la description du plugin est incorrecte : { $technical-details }
plugin-error-too-new = Le plugin ne peut pas être utilisé : le plugin nécessite une version plus récente de Lumenark
plugin-error-access = Le plugin ne peut pas être utilisé : le plugin veut accéder à quelque chose que Lumenark n'autorise pas : { $technical-details }
plugin-error-incomplete = Le plugin ne peut pas être utilisé : le plugin est incomplet : { $technical-details }
plugin-error-damaged = Le plugin ne peut pas être utilisé : le plugin est endommagé : { $technical-details }
plugin-error-too-slow = Le plugin ne peut pas être utilisé : le plugin a pris trop de temps
plugin-error-stopped = Le plugin ne peut pas être utilisé : le plugin s'est arrêté avec une erreur : { $technical-details }

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Intégré
    [installed] Installé
    [fallback] Repli de compatibilité
    [not-offered] Non proposé
   *[missing] Manquant
}
codec-operation = { $operation ->
    [opening] Ouverture
   *[exporting] Exportation
}
codec-provider-built-in = Intégré
codec-provider-original-file-copy = Copie du fichier original
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Fourni { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = Les photos HEIC nécessitent libheif avec un décodeur pour HEVC. Sur Fedora, installez libheif-freeworld depuis RPM Fusion ; sur Ubuntu et Debian, libheif1 et libheif-plugin-libde265. Ensuite, redémarrez l'application
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Toujours disponible
    [installed] Installé
    [jxl-installed] Installé. L'animation, CMJN et les couleurs directes ne sont pas prises en charge
    [avif-installed] Installé. L'exportation HDR 10 bits utilise l'encodeur fourni
    [avif-fallback] Repli de compatibilité : aucun encodeur AV1 système n'a été trouvé. L'exportation HDR 10 bits utilise toujours l'encodeur fourni
    [dng-copy] L'exportation DNG copie le fichier original
    [not-offered] Cette opération n'est pas proposée
    [jxl-export-not-offered] L'exportation JPEG XL n'est pas proposée
    [heic-export-not-offered] L'exportation HEIC n'est pas proposée
    [raw-export-not-offered] L'exportation RAW n'est pas proposée ; exportez vers JPEG, PNG, TIFF, WebP ou AVIF
    [video-opening-not-offered] Les vidéos sont conservées à côté des photos ; d'autres programmes les lisent
   *[video-export-not-offered] L'exportation vidéo n'est pas proposée
}
codec-format-video = Vidéo
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = Les photos JPEG, PNG, TIFF et RAW sont intégrées. HEIC, AVIF, WebP et JPEG XL utilisent les bibliothèques de codecs installées sur cet ordinateur, donc ce qui s'ouvre dépend de ce qui est installé. Apple ProRAW a son propre décodeur JPEG XL dans Lumenark et n'a pas besoin de libjxl. Après avoir installé un codec, appuyez sur Réanalyser.
codec-settings-rescan = Réanalyser
codec-settings-rescan-hint = Recharger les bibliothèques de codecs, par exemple après en avoir installé une
codec-settings-rescan-status = Les bibliothèques de codecs ont été réanalysées
codec-settings-format-header = Format
codec-settings-operation-header = Opération
codec-settings-status-header = Statut
codec-settings-provider-header = Fournisseur et conseils

library-trash-failure = { $path }{ "\u000A" }Détails techniques : { $problem-kind ->
    [refresh-failed] Les fichiers ont été déplacés, mais l'actualisation de la bibliothèque a échoué : { $technical-details }
    [recheck-photo-failed] Impossible de revérifier la photo avant le traitement : { $technical-details }
    [changed-before-processing] Le catalogue ou les fichiers ont changé avant le traitement. Ses entrées ont été conservées ; réessayez l'action de corbeille
    [catalog-changed-during-move] Le catalogue a changé pendant le déplacement des fichiers. Ses entrées ont été conservées ; aucun autre fichier n'a été déplacé
    [recheck-catalog-failed] Impossible de revérifier le catalogue pendant le déplacement des fichiers : { $technical-details }. Ses entrées ont été conservées ; aucun autre fichier n'a été déplacé
    [move-failed] Impossible de déplacer { $problem-path } vers la corbeille : { $technical-details }
    [catalog-changed-retry] Le catalogue a changé pendant le déplacement des fichiers. Ses entrées ont été conservées ; réessayez l'action de corbeille
    [catalog-remove-failed] Les fichiers ont été déplacés vers la corbeille, mais le retrait des entrées du catalogue a échoué : { $technical-details }
    [same-file-as-companion] L'original et son compagnon sont le même fichier
    [compare-companion-failed] Impossible de comparer l'original et son compagnon : { $technical-details }
    [inspect-sidecars-failed] Impossible d'inspecter les fichiers annexes pour { $problem-path } : { $technical-details }
    [sidecar-cataloged-as-photo] Le fichier annexe { $problem-path } est également catalogué comme photo { $problem-other }
    [check-sidecar-cataloged-failed] Impossible de vérifier si le fichier annexe { $problem-path } est catalogué : { $technical-details }
    [check-sidecar-ownership-failed] Impossible de vérifier la propriété du fichier annexe pour { $problem-path } : { $technical-details }
    [sidecar-shared] Le fichier annexe { $problem-path } est également utilisé par { $problem-other } ; sélectionnez chaque photo qui le partage
    [file-shared] { $problem-path } est également utilisé par { $problem-other } (ID de catalogue { $problem-catalog-id }). Sélectionnez chaque copie virtuelle et référence avant de le déplacer vers la corbeille
    [not-regular-file] { $problem-path } n'est pas un fichier régulier
    [file-missing] { $problem-path } est manquant
    [file-inaccessible] { $problem-path } ne peut pas être accédé : { $technical-details }
    [check-shared-failed] Impossible de vérifier si { $problem-path } est partagé : { $technical-details }
    [duplicate-path-in-plan] { $problem-path } a plus d'un chemin dans le plan de suppression ; aucun fichier n'a été déplacé pour les unités concernées
    [same-file-check-failed] Impossible de vérifier si { $problem-path } et { $problem-other } sont le même fichier : { $technical-details } ; aucun fichier n'a été déplacé pour les unités concernées
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Déjà déplacé vers la corbeille :{ $moved }
}

# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Détails techniques : { $problem-kind ->
    [refresh-failed] Les fichiers ont été déplacés, mais l'actualisation de la bibliothèque a échoué : { $technical-details }
    [recheck-photo-failed] Impossible de revérifier la photo avant le traitement : { $technical-details }
    [changed-before-processing] Le catalogue ou les fichiers ont changé avant le traitement. Ses entrées ont été conservées ; réessayez l'action de corbeille
    [catalog-changed-during-move] Le catalogue a changé pendant le déplacement des fichiers. Ses entrées ont été conservées ; aucun autre fichier n'a été déplacé
    [recheck-catalog-failed] Impossible de revérifier le catalogue pendant le déplacement des fichiers : { $technical-details }. Ses entrées ont été conservées ; aucun autre fichier n'a été déplacé
    [move-failed] Impossible de déplacer { $problem-path } vers la corbeille : { $technical-details }
    [catalog-changed-retry] Le catalogue a changé pendant le déplacement des fichiers. Ses entrées ont été conservées ; réessayez l'action de corbeille
    [catalog-remove-failed] Les fichiers ont été déplacés vers la corbeille, mais le retrait des entrées du catalogue a échoué : { $technical-details }
    [same-file-as-companion] L'original et son compagnon sont le même fichier
    [compare-companion-failed] Impossible de comparer l'original et son compagnon : { $technical-details }
    [inspect-sidecars-failed] Impossible d'inspecter les fichiers annexes pour { $problem-path } : { $technical-details }
    [sidecar-cataloged-as-photo] Le fichier annexe { $problem-path } est également catalogué comme photo { $problem-other }
    [check-sidecar-cataloged-failed] Impossible de vérifier si le fichier annexe { $problem-path } est catalogué : { $technical-details }
    [check-sidecar-ownership-failed] Impossible de vérifier la propriété du fichier annexe pour { $problem-path } : { $technical-details }
    [sidecar-shared] Le fichier annexe { $problem-path } est également utilisé par { $problem-other } ; sélectionnez chaque photo qui le partage
    [file-shared] { $problem-path } est également utilisé par { $problem-other } (ID de catalogue { $problem-catalog-id }). Sélectionnez chaque copie virtuelle et référence avant de le déplacer vers la corbeille
    [not-regular-file] { $problem-path } n'est pas un fichier régulier
    [file-missing] { $problem-path } est manquant
    [file-inaccessible] { $problem-path } ne peut pas être accédé : { $technical-details }
    [check-shared-failed] Impossible de vérifier si { $problem-path } est partagé : { $technical-details }
    [duplicate-path-in-plan] { $problem-path } a plus d'un chemin dans le plan de suppression ; aucun fichier n'a été déplacé pour les unités concernées
    [same-file-check-failed] Impossible de vérifier si { $problem-path } et { $problem-other } sont le même fichier : { $technical-details } ; aucun fichier n'a été déplacé pour les unités concernées
   *[raw] { $technical-details }
}

library-sign-trash-problem = Quelqu'un a retiré des photos pour tout le monde, mais { $problem-kind ->
    [refresh-failed] Les fichiers ont été déplacés, mais l'actualisation de la bibliothèque a échoué : { $technical-details }
    [recheck-photo-failed] Impossible de revérifier la photo avant le traitement : { $technical-details }
    [changed-before-processing] Le catalogue ou les fichiers ont changé avant le traitement. Ses entrées ont été conservées ; réessayez l'action de corbeille
    [catalog-changed-during-move] Le catalogue a changé pendant le déplacement des fichiers. Ses entrées ont été conservées ; aucun autre fichier n'a été déplacé
    [recheck-catalog-failed] Impossible de revérifier le catalogue pendant le déplacement des fichiers : { $technical-details }. Ses entrées ont été conservées ; aucun autre fichier n'a été déplacé
    [move-failed] Impossible de déplacer { $problem-path } vers la corbeille : { $technical-details }
    [catalog-changed-retry] Le catalogue a changé pendant le déplacement des fichiers. Ses entrées ont été conservées ; réessayez l'action de corbeille
    [catalog-remove-failed] Les fichiers ont été déplacés vers la corbeille, mais le retrait des entrées du catalogue a échoué : { $technical-details }
    [same-file-as-companion] L'original et son compagnon sont le même fichier
    [compare-companion-failed] Impossible de comparer l'original et son compagnon : { $technical-details }
    [inspect-sidecars-failed] Impossible d'inspecter les fichiers annexes pour { $problem-path } : { $technical-details }
    [sidecar-cataloged-as-photo] Le fichier annexe { $problem-path } est également catalogué comme photo { $problem-other }
    [check-sidecar-cataloged-failed] Impossible de vérifier si le fichier annexe { $problem-path } est catalogué : { $technical-details }
    [check-sidecar-ownership-failed] Impossible de vérifier la propriété du fichier annexe pour { $problem-path } : { $technical-details }
    [sidecar-shared] Le fichier annexe { $problem-path } est également utilisé par { $problem-other } ; sélectionnez chaque photo qui le partage
    [file-shared] { $problem-path } est également utilisé par { $problem-other } (ID de catalogue { $problem-catalog-id }). Sélectionnez chaque copie virtuelle et référence avant de le déplacer vers la corbeille
    [not-regular-file] { $problem-path } n'est pas un fichier régulier
    [file-missing] { $problem-path } est manquant
    [file-inaccessible] { $problem-path } ne peut pas être accédé : { $technical-details }
    [check-shared-failed] Impossible de vérifier si { $problem-path } est partagé : { $technical-details }
    [duplicate-path-in-plan] { $problem-path } a plus d'un chemin dans le plan de suppression ; aucun fichier n'a été déplacé pour les unités concernées
    [same-file-check-failed] Impossible de vérifier si { $problem-path } et { $problem-other } sont le même fichier : { $technical-details } ; aucun fichier n'a été déplacé pour les unités concernées
   *[raw] { $technical-details }
}

library-error-received-not-deleted = { $count ->
    [one] { $count } photo n'a pas pu être supprimée et reste dans la bibliothèque
   *[other] { $count } photos n'ont pas pu être supprimées et restent dans la bibliothèque
} : { $problem-kind ->
    [refresh-failed] Les fichiers ont été déplacés, mais l'actualisation de la bibliothèque a échoué : { $technical-details }
    [recheck-photo-failed] Impossible de revérifier la photo avant le traitement : { $technical-details }
    [changed-before-processing] Le catalogue ou les fichiers ont changé avant le traitement. Ses entrées ont été conservées ; réessayez l'action de corbeille
    [catalog-changed-during-move] Le catalogue a changé pendant le déplacement des fichiers. Ses entrées ont été conservées ; aucun autre fichier n'a été déplacé
    [recheck-catalog-failed] Impossible de revérifier le catalogue pendant le déplacement des fichiers : { $technical-details }. Ses entrées ont été conservées ; aucun autre fichier n'a été déplacé
    [move-failed] Impossible de déplacer { $problem-path } vers la corbeille : { $technical-details }
    [catalog-changed-retry] Le catalogue a changé pendant le déplacement des fichiers. Ses entrées ont été conservées ; réessayez l'action de corbeille
    [catalog-remove-failed] Les fichiers ont été déplacés vers la corbeille, mais le retrait des entrées du catalogue a échoué : { $technical-details }
    [same-file-as-companion] L'original et son compagnon sont le même fichier
    [compare-companion-failed] Impossible de comparer l'original et son compagnon : { $technical-details }
    [inspect-sidecars-failed] Impossible d'inspecter les fichiers annexes pour { $problem-path } : { $technical-details }
    [sidecar-cataloged-as-photo] Le fichier annexe { $problem-path } est également catalogué comme photo { $problem-other }
    [check-sidecar-cataloged-failed] Impossible de vérifier si le fichier annexe { $problem-path } est catalogué : { $technical-details }
    [check-sidecar-ownership-failed] Impossible de vérifier la propriété du fichier annexe pour { $problem-path } : { $technical-details }
    [sidecar-shared] Le fichier annexe { $problem-path } est également utilisé par { $problem-other } ; sélectionnez chaque photo qui le partage
    [file-shared] { $problem-path } est également utilisé par { $problem-other } (ID de catalogue { $problem-catalog-id }). Sélectionnez chaque copie virtuelle et référence avant de le déplacer vers la corbeille
    [not-regular-file] { $problem-path } n'est pas un fichier régulier
    [file-missing] { $problem-path } est manquant
    [file-inaccessible] { $problem-path } ne peut pas être accédé : { $technical-details }
    [check-shared-failed] Impossible de vérifier si { $problem-path } est partagé : { $technical-details }
    [duplicate-path-in-plan] { $problem-path } a plus d'un chemin dans le plan de suppression ; aucun fichier n'a été déplacé pour les unités concernées
    [same-file-check-failed] Impossible de vérifier si { $problem-path } et { $problem-other } sont le même fichier : { $technical-details } ; aucun fichier n'a été déplacé pour les unités concernées
   *[raw] { $technical-details }
}
