"""Empacotamento .giochi (ADR-11) e assinatura (ADR-12)."""

from __future__ import annotations

import hashlib
import io
import json
import shutil
import subprocess
import tarfile
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable

# `native` foi acrescentado ao schema do Giochi app em 02/11/2026: sem ele, as
# ferramentas em Python e os jogos compilados aqui (volley, pacman, cobrinha,
# arcade-volleyball) não tinham como se declarar. O forge herdado do antecessor
# não sabia disso e recusava o pacote com "runtime 'native' desconhecido" — o
# erro só aparece quando se empacota um app deste repositório.
ALLOWED_RUNTIMES = {"godot", "retroarch", "proton", "native"}
REQUIRED_FIELDS = ("title", "developer", "version", "arch", "runtime", "entrypoint")
MAX_METADATA_BYTES = 16 * 1024

#: Nome do script que o empacotador insere no pacote quando o entrypoint e um
#: ELF aarch64 — o mesmo do lado Node (`scripts/lib/compat.mjs`) e o que a
#: documentacao cita. Ver `docs/pacote.md` secao "Compat X11/Wayland".
COMPAT_WRAPPER = "bin/iniciar.sh"
COMPAT_BIN = "/usr/bin/giochi-compat"


class PackageError(ValueError):
    """Pacote invalido (schema, arquivos obrigatorios, assinatura)."""


@dataclass
class PackageResult:
    package: Path
    sha256: str
    size_bytes: int


def _eh_elf(caminho: Path) -> bool:
    """O arquivo comeca com `\x7fELF`?

    O empacotador so decide *se* ha um ELF a embrulhar; quem le o `DT_NEEDED`
    para escolher entre `cage`/Xwayland e KMSDRM e o `giochi-elf-needs` do
    aparelho — a unica implementacao dessa regra.
    """
    try:
        with caminho.open("rb") as fh:
            return fh.read(4) == b"\x7fELF"
    except OSError:
        return False


def _escapar_duplo(texto: str) -> str:
    """Escapa um literal para dentro de aspas duplas do `sh`.

    O nome do binario vem do `metadata.json`: um `$` ou crase dentro de aspas
    duplas seria expandido pelo shell.
    """
    for caractere in ("\\", '"', "$", "`"):
        texto = texto.replace(caractere, "\\" + caractere)
    return texto


def _script_compat(entrypoint: str) -> str:
    """O `bin/iniciar.sh` que chama o wrapper do sistema com o binario do pacote."""
    alvo = entrypoint[len("bin/"):] if entrypoint.startswith("bin/") else entrypoint
    return (
        "#!/bin/sh\n"
        f'exec {COMPAT_BIN} -- "$(dirname "$0")/{_escapar_duplo(alvo)}" "$@"\n'
    )


def _add_membro(tar: tarfile.TarFile, arcname: str, dados: bytes, modo: int) -> None:
    """Escreve um membro gerado em memoria (`tar.add` so aceita arquivo em disco)."""
    info = tarfile.TarInfo(arcname)
    info.size = len(dados)
    info.mode = modo
    tar.addfile(info, io.BytesIO(dados))


def validate_metadata(metadata: dict) -> None:
    for field_name in REQUIRED_FIELDS:
        if not metadata.get(field_name):
            raise PackageError(f"metadata.json sem '{field_name}'")

    if metadata["arch"] != "aarch64":
        raise PackageError(f"arch '{metadata['arch']}' nao e aarch64 (ADR-13)")

    if metadata["runtime"] not in ALLOWED_RUNTIMES:
        raise PackageError(f"runtime '{metadata['runtime']}' desconhecido")

    entry = str(metadata["entrypoint"])
    if not entry.startswith("bin/") or ".." in entry or entry.startswith("/"):
        raise PackageError(f"entrypoint invalido: {entry}")


def build_package(
    source_dir: str | Path,
    output: str | Path,
    *,
    compress_metadata: bool = False,
    allow_proton: bool = True,
) -> PackageResult:
    """Empacota em tar puro na ordem exigida pela ADR-11."""
    src = Path(source_dir)
    out = Path(output)

    metadata_path = src / "metadata.json"
    if not metadata_path.is_file():
        raise PackageError("metadata.json ausente")
    if metadata_path.stat().st_size > MAX_METADATA_BYTES:
        raise PackageError("metadata.json grande demais")

    try:
        metadata = json.loads(metadata_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        raise PackageError(f"metadata.json invalido: {exc}") from exc

    validate_metadata(metadata)
    if not allow_proton and metadata["runtime"] == "proton":
        raise PackageError("runtime 'proton' recusado nesta build")

    cover = src / "capa.png"
    if not cover.is_file():
        raise PackageError("capa.png 320x320 obrigatoria")

    entrypoint = src / metadata["entrypoint"]
    if not entrypoint.is_file():
        raise PackageError(f"entrypoint ausente: {metadata['entrypoint']}")

    # ── Compat X11/Wayland (GIOCHI-APP#15) ─────────────────────────────
    #
    # Jogo arm64 feito para desktop pede X11/Wayland e o console so tem
    # KMSDRM: morre com `cannot open display` ou `libGL.so.1: cannot open
    # shared object file`. O pacote ganha `bin/iniciar.sh` chamando o
    # `/usr/bin/giochi-compat` do sistema, e o `entrypoint` do metadata **do
    # pacote** aponta para ele; o metadata do repositorio continua no binario
    # real. Aplica-se a aarch64 com entrypoint ELF; o resto sai identico.
    compat = None
    if metadata.get("arch") == "aarch64" and _eh_elf(entrypoint):
        colide = any(
            (str(path.relative_to(src)) == COMPAT_WRAPPER
             or str(path.relative_to(src)).startswith(COMPAT_WRAPPER + "/"))
            for path in (src / "bin").rglob("*")
        )
        if colide:
            raise PackageError(
                f"{COMPAT_WRAPPER} ja existe em bin/ — renomeie-o para o "
                "empacotador poder inserir o wrapper giochi-compat"
            )
        compat = _script_compat(metadata["entrypoint"])
        metadata = {**metadata, "entrypoint": COMPAT_WRAPPER}

    out.parent.mkdir(parents=True, exist_ok=True)

    # TODO(ADR-11): zstd -1 opcional em metadata.json. Sem zstd o membro sai
    # como tar puro, que o Launcher aceita (compatibilidade preservada).
    if compress_metadata:
        raise PackageError("compressao de metadata requer zstd (nao implementado)")

    with tarfile.open(out, "w", format=tarfile.USTAR_FORMAT) as tar:
        # Ordem da ADR-11: metadata.json, capa.png, thumb.png (opcional), bin/.
        if compat is None:
            tar.add(metadata_path, arcname="metadata.json", recursive=False)
        else:
            dados = (json.dumps(metadata, ensure_ascii=False, indent=2) + "\n").encode("utf-8")
            _add_membro(tar, "metadata.json", dados, 0o644)
        tar.add(cover, arcname="capa.png", recursive=False)
        thumb = src / "thumb.png"
        if thumb.is_file():
            tar.add(thumb, arcname="thumb.png", recursive=False)

        bin_dir = src / "bin"
        dentro: list[tuple[str, Path | None, bytes | None, int]] = [
            (str(path.relative_to(src)), path, None, 0)
            for path in sorted(bin_dir.rglob("*"))
            if path.is_file()
        ]
        if compat is not None:
            dentro.append((COMPAT_WRAPPER, None, compat.encode("utf-8"), 0o755))
            dentro.sort(key=lambda item: item[0])
        for arcname, path, dados, modo in dentro:
            if path is not None:
                tar.add(path, arcname=arcname, recursive=False)
            else:
                _add_membro(tar, arcname, dados, modo)

    digest = hashlib.sha256(out.read_bytes()).hexdigest()
    return PackageResult(package=out, sha256=digest, size_bytes=out.stat().st_size)


def sign_package(
    package: str | Path,
    private_key: str | Path,
    *,
    version: str,
    openssl: str = "openssl",
) -> tuple[Path, Path]:
    """Gera .sig (Ed25519) + manifesto JSON com SHA-256."""
    pkg = Path(package)
    key = Path(private_key)
    if not pkg.is_file():
        raise PackageError(f"pacote inexistente: {pkg}")
    if not key.is_file():
        raise PackageError(f"chave privada inexistente: {key}")

    sig_path = pkg.with_suffix(pkg.suffix + ".sig")
    manifest_path = pkg.with_suffix(pkg.suffix + ".manifest.json")

    command = [
        openssl, "pkeyutl", "-sign", "-inkey", str(key),
        "-rawin", "-in", str(pkg), "-out", str(sig_path),
    ]
    try:
        subprocess.run(command, check=True, capture_output=True)
    except FileNotFoundError as exc:
        raise PackageError("openssl nao encontrado no PATH") from exc
    except subprocess.CalledProcessError as exc:
        raise PackageError(
            f"openssl falhou: {exc.stderr.decode(errors='replace').strip()}"
        ) from exc

    manifest = {
        "schema_version": "1.0",
        "package": pkg.name,
        "version": version,
        "sha256": hashlib.sha256(pkg.read_bytes()).hexdigest(),
        "size_bytes": pkg.stat().st_size,
        "signature": sig_path.name,
    }
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    return sig_path, manifest_path


def generate_keypair(out_dir: str | Path, openssl: str = "openssl") -> tuple[Path, Path]:
    """openssl genpkey -algorithm ed25519 + extracao da chave publica raw."""
    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    priv = out / "giochi_ed25519.pem"
    pub = out / "pubkey.ed25519"

    subprocess.run(
        [openssl, "genpkey", "-algorithm", "ed25519", "-out", str(priv)],
        check=True,
        capture_output=True,
    )
    der = subprocess.run(
        [openssl, "pkey", "-in", str(priv), "-pubout", "-outform", "DER"],
        check=True,
        capture_output=True,
    ).stdout
    # A chave publica Ed25519 em DER termina com os 32 bytes crus.
    if len(der) < 32:
        raise PackageError("chave publica DER inesperada")
    pub.write_bytes(der[-32:])
    return priv, pub


def find_unpacked_metadata(root: str | Path) -> Iterable[Path]:
    """Pacotes extraidos (metadata.json) sob <root>; util para o modo pasta."""
    for path in sorted(Path(root).glob("*/metadata.json")):
        yield path


def copy_tree(src: str | Path, dst: str | Path) -> None:
    shutil.copytree(src, dst, dirs_exist_ok=True)
