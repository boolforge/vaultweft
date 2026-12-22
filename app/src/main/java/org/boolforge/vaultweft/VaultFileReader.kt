package org.boolforge.vaultweft

import android.content.Context
import android.net.Uri
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.InputStream
import java.nio.charset.StandardCharsets

internal const val MAX_DATABASE_BYTES = 128 * 1024 * 1024
internal const val MAX_KEYFILE_BYTES = 1 * 1024 * 1024
private const val MAX_REVEALED_SECRET_BYTES = 1024 * 1024

/**
 * Reads at most maxBytes and wipes both temporary buffers on every exit path.
 * The returned array belongs to the caller, which must wipe it after use.
 */
internal fun readBounded(input: InputStream, maxBytes: Int): ByteArray {
    require(maxBytes >= 0) { "maxBytes must not be negative" }
    val output = ZeroizingByteArrayOutputStream()
    val buffer = ByteArray(32 * 1024)
    try {
        while (true) {
            val count = input.read(buffer)
            if (count < 0) break
            if (count == 0) {
                val single = input.read()
                if (single < 0) break
                if (output.size() >= maxBytes) {
                    throw IOException("El archivo supera el límite de tamaño permitido.")
                }
                output.write(single)
                continue
            }
            if (count > maxBytes - output.size()) {
                throw IOException("El archivo supera el límite de tamaño permitido.")
            }
            output.write(buffer, 0, count)
        }
        return output.toByteArray()
    } finally {
        buffer.fill(0)
        output.wipe()
    }
}

private class ZeroizingByteArrayOutputStream : ByteArrayOutputStream() {
    fun wipe() {
        buf.fill(0)
        reset()
    }
}

/**
 * Opens a SAF document without unbounded readBytes(), and clears all temporary
 * byte arrays after the Rust engine has copied and processed them.
 */
internal fun openVaultFromDocuments(
    context: Context,
    databaseUri: Uri,
    keyfileUri: Uri?,
    password: String,
): VaultSession {
    val passwordBytes = password.toByteArray(StandardCharsets.UTF_8)
    var databaseBytes: ByteArray? = null
    var keyfileBytes: ByteArray? = null

    try {
        databaseBytes = context.contentResolver.openInputStream(databaseUri)?.use {
            readBounded(it, MAX_DATABASE_BYTES)
        } ?: throw IOException("Android no pudo abrir el archivo de la bóveda.")

        return if (keyfileUri == null) {
            openVault(databaseBytes, passwordBytes)
        } else {
            keyfileBytes = context.contentResolver.openInputStream(keyfileUri)?.use {
                readBounded(it, MAX_KEYFILE_BYTES)
            } ?: throw IOException("Android no pudo abrir el archivo de clave.")
            openVaultWithKeyfile(databaseBytes, passwordBytes, keyfileBytes)
        }
    } finally {
        passwordBytes.fill(0)
        databaseBytes?.fill(0)
        keyfileBytes?.fill(0)
    }
}

/**
 * Retrieves a password only after an explicit UI action. The temporary bytes
 * are cleared and the Rust handle is closed even when conversion fails.
 */
internal fun readEntryPassword(session: VaultSession, entryId: String): String {
    val secret = session.passwordBytesForEntry(entryId)
    try {
        val length = secret.len()
        if (length > MAX_REVEALED_SECRET_BYTES.toULong()) {
            throw IOException("El secreto supera el límite de visualización.")
        }
        val bytes = ByteArray(length.toInt())
        try {
            for (index in bytes.indices) {
                bytes[index] = secret.byteAt(index.toULong()).toByte()
            }
            return String(bytes, StandardCharsets.UTF_8)
        } finally {
            bytes.fill(0)
        }
    } finally {
        secret.close()
    }
}
