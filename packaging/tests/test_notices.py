
import copy
import io
import stat
import subprocess
import sys
import tarfile
import tempfile
import unittest
import warnings
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import check_package_notices as package_check  # noqa: E402
import customize_installers as installer_customize  # noqa: E402
import generate_notices as notices  # noqa: E402


class NoticeTestCase(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        (self.root / "assets").mkdir()
        (self.root / "assets" / "LICENSE.txt").write_text(
            "Asset license\n", encoding="utf-8"
        )
        self.package_root = self.root / "registry" / "demo-1.0.0"
        self.package_root.mkdir(parents=True)
        (self.package_root / "Cargo.toml").write_text("", encoding="utf-8")
        self.upstream_text = "Upstream notice  \nsecond line\n"
        (self.package_root / "NOTICES.md").write_bytes(self.upstream_text.encode())
        self.license_text = "Permission is hereby granted.\n"
        self.license_source = self.package_root / "LICENSE"
        self.license_source.write_bytes(self.license_text.encode())
        self.config = {
            "cargo-about-version": "0.9.3",
            "python-minimum": "3.11",
            "assets": [
                {
                    "name": "Demo asset",
                    "path": "assets/demo.bin",
                    "license": "MIT",
                    "source": "https://example.com/demo",
                    "attribution": "Demo authors",
                    "files": ["assets/LICENSE.txt"],
                }
            ],
            "crate_files": [],
            "canonical_fallbacks": [],
        }
        self.about = {"targets": ["x86_64-unknown-linux-gnu"]}

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def crate(self, name: str = "demo") -> dict:
        return {
            "name": name,
            "version": "1.0.0",
            "license": "MIT",
            "repository": f"https://example.com/{name}",
            "manifest_path": str(self.package_root / "Cargo.toml"),
            "source": "registry+https://example.com/index",
        }

    def data(self) -> dict:
        first = self.crate("zeta")
        second = self.crate("alpha")
        return {
            "overview": [{"name": "MIT License", "count": 2}],
            "licenses": [
                {
                    "name": "MIT License",
                    "id": "MIT",
                    "text": self.license_text,
                    "source_path": str(self.license_source),
                    "used_by": [{"crate": first}, {"crate": second}],
                }
            ],
            "crates": [{"package": first}, {"package": second}],
        }

    def single_data(self) -> dict:
        data = self.data()
        crate = self.crate("zeta")
        data["crates"] = [{"package": crate}]
        data["licenses"][0]["used_by"] = [{"crate": crate}]
        return data

    def test_text_block_preserves_text_and_extends_fence(self) -> None:
        text = "before\n```\nafter\n"
        rendered = notices.text_block(text)
        self.assertTrue(rendered.startswith("````text\n"))
        self.assertIn(text, rendered)
        self.assertTrue(rendered.endswith("````\n\n"))

    def test_crlf_inputs_are_preserved(self) -> None:
        text = "first\r\nsecond\r\n"
        path = self.root / "assets" / "CRLF.txt"
        path.write_bytes(text.encode())
        self.assertEqual(notices.read_within_root(self.root, "assets/CRLF.txt"), text)
        (self.package_root / "NOTICE").write_bytes(text.encode())
        rendered = notices.render_notice(
            self.single_data(), self.config, self.about, self.root
        )
        self.assertIn(text, rendered)

    def test_render_is_deterministic_and_omits_absolute_paths(self) -> None:
        data = self.data()
        first = notices.render_notice(data, self.config, self.about, self.root)
        data["licenses"][0]["used_by"].reverse()
        data["crates"].reverse()
        second = notices.render_notice(data, self.config, self.about, self.root)
        self.assertEqual(first, second)
        self.assertNotIn(str(self.root), first)
        self.assertNotIn("/home/developer", first)
        self.assertLess(first.index("alpha 1.0.0"), first.index("zeta 1.0.0"))

    def test_duplicate_license_text_variants_are_deterministic(self) -> None:
        data = self.data()
        variant = copy.deepcopy(data["licenses"][0])
        variant["used_by"] = [{"crate": self.crate("beta")}]
        data["licenses"].append(variant)
        first = notices.render_crates(data)
        data["licenses"].reverse()
        second = notices.render_crates(data)
        self.assertEqual(first, second)

    def test_standard_and_additional_crate_files_are_verbatim(self) -> None:
        patent_text = "Patent notice  \r\nsecond line\r\n"
        (self.package_root / "PATENTS").write_bytes(patent_text.encode())
        additional = self.package_root / "fonts" / "Custom.txt"
        additional.parent.mkdir()
        additional.write_bytes(b"Custom attribution\n")
        self.config["crate_files"] = [
            {
                "crate": "zeta",
                "version": "1.0.0",
                "path": "fonts/Custom.txt",
                "reason": "Reviewed additional attribution.",
            }
        ]
        rendered = notices.render_notice(self.data(), self.config, self.about, self.root)
        self.assertIn(patent_text, rendered)
        self.assertIn("`PATENTS`", rendered)
        self.assertIn("Custom attribution\n", rendered)
        self.assertIn("`fonts/Custom.txt`", rendered)
        self.assertIn("Reviewed additional attribution.", rendered)

    def test_missing_additional_file_is_fatal(self) -> None:
        self.config["crate_files"] = [
            {"crate": "zeta", "version": "1.0.0", "path": "fonts/Missing.txt"}
        ]
        with self.assertRaises(notices.NoticeError):
            notices.render_notice(self.data(), self.config, self.about, self.root)

    def test_unapproved_canonical_fallback_is_fatal(self) -> None:
        data = self.data()
        data["licenses"][0]["source_path"] = None
        with self.assertRaises(notices.NoticeError):
            notices.render_notice(data, self.config, self.about, self.root)

    def test_canonical_fallback_requires_exact_text_and_crate_set(self) -> None:
        data = self.data()
        license_info = data["licenses"][0]
        license_info["source_path"] = None
        self.config["canonical_fallbacks"] = [
            {
                "id": "MIT",
                "text_sha256": notices.text_hash(license_info["text"]),
                "reason": "Reviewed canonical text.",
                "crates": ["alpha 1.0.0", "zeta 1.0.0"],
            }
        ]
        rendered = notices.render_notice(data, self.config, self.about, self.root)
        self.assertIn(self.license_text, rendered)

        self.config["canonical_fallbacks"][0]["crates"] = ["alpha 1.0.0"]
        with self.assertRaises(notices.NoticeError):
            notices.render_notice(data, self.config, self.about, self.root)

        self.config["canonical_fallbacks"][0]["crates"] = [
            "alpha 1.0.0",
            "zeta 1.0.0",
        ]
        self.config["canonical_fallbacks"][0]["text_sha256"] = "0" * 64
        with self.assertRaises(notices.NoticeError):
            notices.render_notice(data, self.config, self.about, self.root)

    def test_missing_packaged_license_source_is_fatal(self) -> None:
        data = self.data()
        data["licenses"][0]["source_path"] = str(self.root / "missing-LICENSE")
        with self.assertRaises(notices.NoticeError):
            notices.render_notice(data, self.config, self.about, self.root)

    def test_legacy_encoding_must_be_explicit(self) -> None:
        (self.package_root / "PATENTS").write_bytes(b"Alliance \x93quoted\x94\r\n")
        with self.assertRaises(notices.NoticeError):
            notices.render_notice(self.single_data(), self.config, self.about, self.root)

        self.config["crate_files"] = [
            {
                "crate": "zeta",
                "version": "1.0.0",
                "path": "PATENTS",
                "encoding": "cp1252",
                "reason": "Reviewed upstream encoding.",
            }
        ]
        rendered = notices.render_notice(
            self.single_data(), self.config, self.about, self.root
        )
        self.assertIn("Alliance \u201cquoted\u201d\r\n", rendered)
        self.assertIn("`cp1252`", rendered)
        self.assertIn("Source SHA-256", rendered)

    def test_symlink_escape_is_rejected_and_secret_is_not_emitted(self) -> None:
        secret = self.root / "secret.txt"
        secret.write_text("TOP SECRET\n", encoding="utf-8")
        link = self.package_root / "NOTICE"
        try:
            link.symlink_to(secret)
        except OSError as error:
            self.skipTest(f"symlinks are unavailable: {error}")
        with self.assertRaises(notices.NoticeError):
            notices.render_notice(self.single_data(), self.config, self.about, self.root)
        link.unlink()
        rendered = notices.render_notice(
            self.single_data(), self.config, self.about, self.root
        )
        self.assertNotIn("TOP SECRET", rendered)

    def test_nonstandard_cargo_about_source_symlink_is_rejected(self) -> None:
        secret = self.root / "secret-legal.txt"
        secret.write_text("TOP SECRET\n", encoding="utf-8")
        link = self.package_root / "legal.txt"
        try:
            link.symlink_to(secret)
        except OSError as error:
            self.skipTest(f"symlinks are unavailable: {error}")
        data = self.single_data()
        data["licenses"][0]["text"] = "TOP SECRET\n"
        data["licenses"][0]["source_path"] = str(link)
        with self.assertRaises(notices.NoticeError):
            notices.render_notice(data, self.config, self.about, self.root)
        link.unlink()
        data["licenses"][0]["text"] = self.license_text
        data["licenses"][0]["source_path"] = str(self.license_source)
        rendered = notices.render_notice(data, self.config, self.about, self.root)
        self.assertNotIn("TOP SECRET", rendered)

    def test_aggregated_variant_requires_per_crate_fallback(self) -> None:
        data = self.data()
        beta_root = self.root / "registry" / "beta-1.0.0"
        beta_root.mkdir()
        (beta_root / "Cargo.toml").write_text("", encoding="utf-8")
        beta = self.crate("beta")
        beta["manifest_path"] = str(beta_root / "Cargo.toml")
        data["crates"].append({"package": beta})
        data["licenses"][0]["used_by"].append({"crate": beta})
        with self.assertRaises(notices.NoticeError):
            notices.render_notice(data, self.config, self.about, self.root)

        self.config["canonical_fallbacks"] = [
            {
                "id": "MIT",
                "text_sha256": notices.text_hash(self.license_text),
                "reason": "Reviewed sourceless beta fallback.",
                "crates": ["beta 1.0.0"],
            }
        ]
        rendered = notices.render_notice(data, self.config, self.about, self.root)
        self.assertIn("beta 1.0.0", rendered)

    def test_harvested_nonstandard_source_has_relative_provenance(self) -> None:
        legal = self.package_root / "legal.txt"
        legal.write_bytes(self.license_text.encode())
        data = self.single_data()
        data["licenses"][0]["source_path"] = str(legal)
        rendered = notices.render_notice(data, self.config, self.about, self.root)
        self.assertIn("`legal.txt`", rendered)
        self.assertIn("Validated cargo-about source path.", rendered)
        self.assertIn("Source SHA-256", rendered)

    def test_external_source_is_rejected_even_when_text_matches(self) -> None:
        outside = self.root / "outside-LICENSE"
        outside.write_bytes(self.license_text.encode())
        data = self.single_data()
        data["licenses"][0]["source_path"] = str(outside)
        with self.assertRaises(notices.NoticeError):
            notices.render_notice(data, self.config, self.about, self.root)

    def test_missing_license_text_is_fatal(self) -> None:
        data = self.data()
        data["licenses"][0]["text"] = ""
        with self.assertRaises(notices.NoticeError):
            notices.validate_data(data)

    def test_crate_license_coverage_mismatch_is_fatal(self) -> None:
        data = self.data()
        data["licenses"][0]["used_by"].pop()
        with self.assertRaises(notices.NoticeError):
            notices.validate_data(data)

    def test_asset_path_cannot_escape_repository(self) -> None:
        with self.assertRaises(notices.NoticeError):
            notices.read_within_root(self.root, "../outside")


class PackageCheckTestCase(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        self.expected = self.root / "expected"
        self.expected.mkdir()
        self.notice_bytes = b"reviewed notice\n"
        self.license_bytes = b"reviewed license\n"
        (self.expected / "NOTICE").write_bytes(self.notice_bytes)
        (self.expected / "LICENSE").write_bytes(self.license_bytes)
        self.package = self.root / "package"
        self.package.mkdir()

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def make_pair(
        self,
        directory: Path,
        notice: bytes | None = None,
        license_bytes: bytes | None = None,
    ) -> None:
        directory.mkdir(parents=True, exist_ok=True)
        (directory / "NOTICE").write_bytes(
            self.notice_bytes if notice is None else notice
        )
        (directory / "LICENSE").write_bytes(
            self.license_bytes if license_bytes is None else license_bytes
        )

    def make_zip(
        self,
        path: Path,
        prefix: str,
        notice: bytes | None = None,
        license_bytes: bytes | None = None,
    ) -> None:
        with zipfile.ZipFile(path, "w") as bundle:
            bundle.writestr(
                f"{prefix}/NOTICE" if prefix else "NOTICE",
                self.notice_bytes if notice is None else notice,
            )
            bundle.writestr(
                f"{prefix}/LICENSE" if prefix else "LICENSE",
                self.license_bytes if license_bytes is None else license_bytes,
            )

    def make_tar(
        self,
        path: Path,
        prefix: str,
        notice: bytes | None = None,
        license_bytes: bytes | None = None,
    ) -> None:
        with tarfile.open(path, "w:xz") as bundle:
            for filename, contents in (
                ("NOTICE", self.notice_bytes if notice is None else notice),
                ("LICENSE", self.license_bytes if license_bytes is None else license_bytes),
            ):
                info = tarfile.TarInfo(f"{prefix}/{filename}" if prefix else filename)
                info.size = len(contents)
                bundle.addfile(info, io.BytesIO(contents))

    def verify(self, package: Path, prefix: str = "") -> str:
        return package_check.verify_package(
            package,
            self.expected / "NOTICE",
            self.expected / "LICENSE",
            prefix,
        )

    def test_exact_directory_pair_is_accepted(self) -> None:
        self.make_pair(self.package)
        self.assertEqual(
            self.verify(self.package), str(self.package / "NOTICE")
        )

    def test_nested_pair_does_not_satisfy_root(self) -> None:
        self.make_pair(self.package / "nested")
        with self.assertRaises(package_check.PackageError):
            self.verify(self.package)
        self.assertEqual(
            self.verify(self.package, "nested"),
            str(self.package / "nested" / "NOTICE"),
        )

    def test_mismatched_exact_pair_is_rejected(self) -> None:
        self.make_pair(self.package, notice=b"stale notice\n")
        with self.assertRaises(package_check.PackageError):
            self.verify(self.package)

    def test_zip_and_tar_archives_use_exact_member_paths(self) -> None:
        zip_path = self.root / "good.zip"
        tar_path = self.root / "good.tar.xz"
        self.make_zip(zip_path, "bundle")
        self.make_tar(tar_path, "bundle")
        self.assertEqual(self.verify(zip_path, "bundle"), "bundle/NOTICE")
        self.assertEqual(self.verify(tar_path, "bundle"), "bundle/NOTICE")

    def test_windows_style_root_zip_is_accepted(self) -> None:
        archive = self.root / "windows.zip"
        self.make_zip(archive, "")
        self.assertEqual(self.verify(archive), "NOTICE")

    def test_single_root_archive_verification(self) -> None:
        archive = self.root / "source.tar.xz"
        self.make_tar(archive, "source-root")
        self.assertEqual(package_check.single_archive_root(archive), "source-root")
        self.assertEqual(
            package_check.verify_package(
                archive,
                self.expected / "NOTICE",
                self.expected / "LICENSE",
                package_check.single_archive_root(archive),
            ),
            "source-root/NOTICE",
        )

    def test_file_directory_prefix_collision_is_rejected(self) -> None:
        archive = self.root / "collision.zip"
        with zipfile.ZipFile(archive, "w") as bundle:
            bundle.writestr("package", b"not a directory\n")
            bundle.writestr("package/LICENSE", self.license_bytes)
            bundle.writestr("package/NOTICE", self.notice_bytes)
        with self.assertRaises(package_check.PackageError):
            self.verify(archive, "package")
        with self.assertRaises(package_check.PackageError):
            package_check.single_archive_root(archive)

    def test_srpm_source_layout_has_root_and_nested_pairs(self) -> None:
        stage = self.root / "lumenark-0.1.0"
        self.make_pair(stage)
        nested = stage / "usr" / "share" / "licenses" / "lumenark"
        self.make_pair(nested)
        archive = self.root / "srpm-source.tar.gz"
        with tarfile.open(archive, "w:gz") as bundle:
            for path in (stage, *sorted(stage.rglob("*"))):
                bundle.add(
                    path,
                    arcname=path.relative_to(stage.parent).as_posix(),
                    recursive=False,
                )
        root = package_check.single_archive_root(archive)
        self.assertEqual(root, stage.name)
        self.assertEqual(
            package_check.verify_archive(
                archive, self.expected / "NOTICE", self.expected / "LICENSE", root
            ),
            f"{root}/NOTICE",
        )
        nested_prefix = f"{root}/usr/share/licenses/lumenark"
        self.assertEqual(
            package_check.verify_archive(
                archive,
                self.expected / "NOTICE",
                self.expected / "LICENSE",
                nested_prefix,
            ),
            f"{nested_prefix}/NOTICE",
        )

    def test_unsafe_prefixes_are_rejected(self) -> None:
        for prefix in (".", "../outside", "/absolute", "C:\\outside", "./", "dir//", "dir/./"):
            with self.subTest(prefix=prefix):
                with self.assertRaises(package_check.PackageError):
                    package_check.prefix_parts(prefix)

    def test_one_bad_archive_cannot_hide_behind_a_good_one(self) -> None:
        good = self.root / "good.zip"
        bad = self.root / "bad.zip"
        self.make_zip(good, "bundle")
        self.make_zip(bad, "bundle", notice=b"stale notice\n")
        self.assertEqual(self.verify(good, "bundle"), "bundle/NOTICE")
        with self.assertRaises(package_check.PackageError):
            self.verify(bad, "bundle")

    def test_nested_archive_pair_does_not_satisfy_top_level(self) -> None:
        archive = self.root / "nested.zip"
        self.make_zip(archive, "nested")
        with self.assertRaises(package_check.PackageError):
            self.verify(archive)
        self.assertEqual(self.verify(archive, "nested"), "nested/NOTICE")

    def test_duplicate_archive_members_are_rejected(self) -> None:
        archive = self.root / "duplicate.zip"
        with warnings.catch_warnings():
            warnings.simplefilter("ignore", UserWarning)
            with zipfile.ZipFile(archive, "w") as bundle:
                bundle.writestr("NOTICE", self.notice_bytes)
                bundle.writestr("NOTICE", self.notice_bytes)
                bundle.writestr("LICENSE", self.license_bytes)
        with self.assertRaises(package_check.PackageError):
            self.verify(archive)

    def test_alias_archive_members_are_rejected(self) -> None:
        for index, alias in enumerate(("./NOTICE", "dir/../NOTICE")):
            with self.subTest(alias=alias):
                archive = self.root / f"alias-{index}.zip"
                with zipfile.ZipFile(archive, "w") as bundle:
                    bundle.writestr("NOTICE", self.notice_bytes)
                    bundle.writestr(alias, b"attacker notice\n")
                    bundle.writestr("LICENSE", self.license_bytes)
                with self.assertRaises(package_check.PackageError):
                    self.verify(archive)

    def test_nonregular_zip_member_is_rejected(self) -> None:
        archive = self.root / "fifo.zip"
        with zipfile.ZipFile(archive, "w") as bundle:
            info = zipfile.ZipInfo("NOTICE")
            info.external_attr = (stat.S_IFIFO | 0o600) << 16
            bundle.writestr(info, self.notice_bytes)
            bundle.writestr("LICENSE", self.license_bytes)
        with self.assertRaises(package_check.PackageError):
            self.verify(archive)

    def test_permission_only_zip_mode_is_accepted(self) -> None:
        archive = self.root / "permission-only.zip"
        with zipfile.ZipFile(archive, "w") as bundle:
            for filename, contents in (
                ("NOTICE", self.notice_bytes),
                ("LICENSE", self.license_bytes),
            ):
                info = zipfile.ZipInfo(filename)
                info.external_attr = 0o600 << 16
                bundle.writestr(info, contents)
        self.assertEqual(self.verify(archive), "NOTICE")


class InstallerCustomizeTestCase(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        self.path = self.root / "installer"

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def test_shell_customization_is_exact_and_idempotent(self) -> None:
        original = "before\n" + installer_customize.SHELL_MARKER + "after\n"
        updated = installer_customize.customize_shell(original, self.path)
        self.assertIn(installer_customize.SHELL_INJECTION, updated)
        self.assertIn("share/lumenark/locales", updated)
        self.assertEqual(
            installer_customize.customize_shell(updated, self.path), updated
        )
        self.assertEqual(
            installer_customize.customize_shell(updated, self.path, check=True),
            updated,
        )
        with self.assertRaises(installer_customize.CustomizeError):
            installer_customize.customize_shell(original, self.path, check=True)
        with self.assertRaises(installer_customize.CustomizeError):
            installer_customize.customize_shell("changed template\n", self.path)

    def test_mixed_customized_and_original_markers_are_rejected(self) -> None:
        updated = installer_customize.customize_shell(
            installer_customize.SHELL_MARKER, self.path
        )
        mixed = updated + installer_customize.SHELL_MARKER
        for check in (False, True):
            with self.subTest(check=check):
                with self.assertRaises(installer_customize.CustomizeError):
                    installer_customize.customize_shell(mixed, self.path, check=check)

    def test_changed_customized_block_is_rejected(self) -> None:
        updated = installer_customize.customize_shell(
            installer_customize.SHELL_MARKER, self.path
        )
        changed = updated.replace("need_cmd cp", "need_cmd not-cp")
        with self.assertRaises(installer_customize.CustomizeError):
            installer_customize.customize_shell(changed, self.path, check=True)

    def test_powershell_customization_adds_source_and_destination(self) -> None:
        original = (
            installer_customize.POWERSHELL_RETURN_MARKER
            + installer_customize.POWERSHELL_INSTALL_MARKER
        )
        updated = installer_customize.customize_powershell(original, self.path)
        self.assertIn('"notice_dir" = $tmp', updated)
        self.assertIn("$artifacts[\"notice_dir\"]", updated)
        self.assertIn("share/doc/lumenark", updated)
        self.assertIn("share/lumenark/locales", updated)
        self.assertEqual(
            installer_customize.customize_powershell(updated, self.path, check=True),
            updated,
        )

    def test_homebrew_notice_is_explicit_not_a_leftover(self) -> None:
        updated = installer_customize.customize_homebrew(
            installer_customize.HOMEBREW_MARKER, self.path
        )
        self.assertIn('pkgshare.install "NOTICE"', updated)
        self.assertIn('Dir["*"] - doc_files - ["NOTICE", "locales"]', updated)
        self.assertIn('(share/"lumenark").install "locales"', updated)
        self.assertEqual(
            installer_customize.customize_homebrew(updated, self.path, check=True),
            updated,
        )

    def test_missing_required_application_is_fatal(self) -> None:
        (self.root / "other-installer.sh").write_text("", encoding="utf-8")
        with self.assertRaises(installer_customize.CustomizeError):
            installer_customize.application_names(self.root)

    def test_global_fixture_verifies_archive_and_template_formats(self) -> None:
        repository = self.root / "repository"
        distrib = repository / "target" / "distrib"
        distrib.mkdir(parents=True)
        (repository / "LICENSE").write_bytes(b"license\n")
        (repository / "NOTICE").write_bytes(b"notice\n")

        def add_tar(path: Path, prefix: str, compression: str) -> None:
            with tarfile.open(path, f"w:{compression}") as bundle:
                for filename, contents in (("LICENSE", b"license\n"), ("NOTICE", b"notice\n")):
                    info = tarfile.TarInfo(f"{prefix}/{filename}")
                    info.size = len(contents)
                    bundle.addfile(info, io.BytesIO(contents))

        for app in installer_customize.REQUIRED_APPLICATIONS:
            (distrib / f"{app}-installer.sh").write_text(
                installer_customize.SHELL_MARKER, encoding="utf-8"
            )
            (distrib / f"{app}-installer.ps1").write_text(
                installer_customize.POWERSHELL_RETURN_MARKER
                + installer_customize.POWERSHELL_INSTALL_MARKER,
                encoding="utf-8",
            )
            (distrib / f"{app}.rb").write_text(
                installer_customize.HOMEBREW_MARKER, encoding="utf-8"
            )
            add_tar(distrib / f"{app}-npm-package.tar.gz", "package", "gz")
            unix_name = f"{app}-x86_64-unknown-linux-gnu"
            add_tar(distrib / f"{unix_name}.tar.xz", unix_name, "xz")
            with zipfile.ZipFile(
                distrib / f"{app}-x86_64-pc-windows-msvc.zip", "w"
            ) as bundle:
                bundle.writestr("LICENSE", b"license\n")
                bundle.writestr("NOTICE", b"notice\n")

        with zipfile.ZipFile(
            distrib / "Lumenark-x86_64-apple-darwin.app.zip", "w"
        ) as bundle:
            bundle.writestr("Lumenark.app/Contents/Resources/LICENSE", b"license\n")
            bundle.writestr("Lumenark.app/Contents/Resources/NOTICE", b"notice\n")
        add_tar(distrib / "source.tar.gz", "lumenark-app-0.1.0", "gz")
        self.assertEqual(len(installer_customize.customize_all(distrib)), 3)
        self.assertEqual(installer_customize.customize_all(distrib, check=True), [])
        self.assertEqual(
            installer_customize.verify_global_artifacts(distrib, repository), 5
        )

    def test_npm_archive_requires_exact_package_root(self) -> None:
        repository = self.root / "npm-repository"
        repository.mkdir()
        (repository / "LICENSE").write_bytes(b"license\n")
        (repository / "NOTICE").write_bytes(b"notice\n")
        archive = self.root / "wrong-npm-root.tar.gz"
        with tarfile.open(archive, "w:gz") as bundle:
            for filename, contents in (
                ("not-package/LICENSE", b"license\n"),
                ("not-package/NOTICE", b"notice\n"),
            ):
                info = tarfile.TarInfo(filename)
                info.size = len(contents)
                bundle.addfile(info, io.BytesIO(contents))
        with self.assertRaises(installer_customize.CustomizeError):
            installer_customize.verify_npm_archive(archive, repository)

    def test_source_archive_requires_one_safe_root(self) -> None:
        archive = self.root / "source.tar.gz"
        with tarfile.open(archive, "w:gz") as bundle:
            for name in ("one/LICENSE", "two/NOTICE"):
                info = tarfile.TarInfo(name)
                info.size = 1
                bundle.addfile(info, io.BytesIO(b"x"))
        with self.assertRaises(installer_customize.CustomizeError):
            installer_customize.source_prefix(archive)


class CheckoutTestCase(unittest.TestCase):
    def test_windows_checkout_keeps_notice_bytes(self) -> None:
        repository = Path(__file__).resolve().parents[2]
        git = ["git", "-c", "safe.directory=*", "-C", str(repository)]
        with tempfile.TemporaryDirectory() as directory:
            subprocess.run(
                [
                    *git, "-c", "core.autocrlf=true", "checkout-index",
                    f"--prefix={directory}/", "LICENSE", "NOTICE",
                ],
                check=True,
            )
            for name in ("LICENSE", "NOTICE"):
                stored = subprocess.run(
                    [*git, "show", f":{name}"], check=True, capture_output=True
                ).stdout
                self.assertEqual((Path(directory) / name).read_bytes(), stored, name)


if __name__ == "__main__":
    unittest.main()
