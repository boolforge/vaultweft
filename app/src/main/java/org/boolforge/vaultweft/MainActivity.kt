package org.boolforge.vaultweft

import android.content.Context
import android.net.Uri
import android.os.Bundle
import android.provider.OpenableColumns
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.util.Locale

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            VaultweftApp()
        }
    }
}

private data class SelectedDocument(
    val uri: Uri,
    val displayName: String,
    val sizeBytes: Long?,
    val looksLikeKdbx: Boolean,
)

private val VaultweftColors = darkColorScheme(
    primary = Color(0xFF80CBC4),
    onPrimary = Color(0xFF00201D),
    secondary = Color(0xFFB2DFDB),
    background = Color.Black,
    surface = Color(0xFF090909),
    onBackground = Color.White,
    onSurface = Color.White,
)

@Composable
private fun VaultweftApp() {
    val context = LocalContext.current
    var selectedDocument by remember { mutableStateOf<SelectedDocument?>(null) }

    val openDocument = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            val metadata = queryDocumentMetadata(context, uri)
            selectedDocument = SelectedDocument(
                uri = uri,
                displayName = metadata.first,
                sizeBytes = metadata.second,
                looksLikeKdbx = isKdbxFile(metadata.first),
            )
        }
    }

    MaterialTheme(colorScheme = VaultweftColors) {
        Surface(
            modifier = Modifier.fillMaxSize(),
            color = Color.Black,
            contentColor = Color.White,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .windowInsetsPadding(WindowInsets.safeDrawing)
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 24.dp, vertical = 32.dp),
                verticalArrangement = Arrangement.spacedBy(24.dp),
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(
                        text = "Vaultweft",
                        style = MaterialTheme.typography.headlineLarge,
                        fontWeight = FontWeight.Bold,
                    )
                    Text(
                        text = "Bóveda local. Sin red, sin telemetría.",
                        style = MaterialTheme.typography.titleMedium,
                        color = Color(0xFFBDBDBD),
                    )
                }

                Card(
                    modifier = Modifier.fillMaxWidth(),
                    colors = CardDefaults.cardColors(containerColor = Color(0xFF090909)),
                    border = BorderStroke(1.dp, Color(0xFF424242)),
                ) {
                    Column(
                        modifier = Modifier.padding(20.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Text(
                            text = "Estado del motor",
                            style = MaterialTheme.typography.titleLarge,
                            fontWeight = FontWeight.SemiBold,
                        )
                        Text(
                            text = "El núcleo Rust ya incorpora lectura KDBX 3/4 y validación KDBX 4.1.",
                            style = MaterialTheme.typography.bodyLarge,
                        )
                        Text(
                            text = "El puente nativo Rust ↔ Android ya se genera y empaqueta. La pantalla todavía no abre ni descifra archivos.",
                            style = MaterialTheme.typography.bodyMedium,
                            color = Color(0xFFFFD180),
                        )
                    }
                }

                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Text(
                        text = "Base de datos",
                        style = MaterialTheme.typography.titleLarge,
                        fontWeight = FontWeight.SemiBold,
                    )
                    Button(
                        onClick = { openDocument.launch(arrayOf("*/*")) },
                        modifier = Modifier
                            .fillMaxWidth()
                            .heightIn(min = 56.dp),
                    ) {
                        Text("Seleccionar archivo KDBX", fontSize = 16.sp)
                    }
                    Text(
                        text = "La selección usa el selector de documentos de Android (SAF). No se solicita acceso general al almacenamiento.",
                        style = MaterialTheme.typography.bodySmall,
                        color = Color(0xFFBDBDBD),
                    )
                }

                selectedDocument?.let { document ->
                    Card(
                        modifier = Modifier.fillMaxWidth(),
                        colors = CardDefaults.cardColors(containerColor = Color(0xFF101010)),
                        border = BorderStroke(1.dp, Color(0xFF80CBC4)),
                    ) {
                        Column(
                            modifier = Modifier.padding(20.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Text(
                                text = "Archivo seleccionado",
                                style = MaterialTheme.typography.titleMedium,
                                color = Color(0xFF80CBC4),
                                fontWeight = FontWeight.SemiBold,
                            )
                            Text(
                                text = document.displayName,
                                style = MaterialTheme.typography.bodyLarge,
                                fontWeight = FontWeight.Medium,
                            )
                            Text(
                                text = formatBytes(document.sizeBytes),
                                style = MaterialTheme.typography.bodyMedium,
                                color = Color(0xFFBDBDBD),
                            )
                            Text(
                                text = if (document.looksLikeKdbx) {
                                    "Extensión KDB/KDBX reconocida."
                                } else {
                                    "La extensión no parece KDB o KDBX."
                                },
                                style = MaterialTheme.typography.bodySmall,
                                color = if (document.looksLikeKdbx) {
                                    Color(0xFF80CBC4)
                                } else {
                                    Color(0xFFFFD180)
                                },
                            )
                            Text(
                                text = "El contenido no se ha leído, validado ni descifrado.",
                                style = MaterialTheme.typography.bodySmall,
                                color = Color(0xFFFFD180),
                            )
                        }
                    }
                }

                Spacer(modifier = Modifier.heightIn(min = 8.dp))
                Text(
                    text = "Construcción incremental: primero seguridad y compatibilidad; después integración de hardware y servicios Android.",
                    style = MaterialTheme.typography.bodySmall,
                    color = Color(0xFF9E9E9E),
                )
            }
        }
    }
}

private fun queryDocumentMetadata(context: Context, uri: Uri): Pair<String, Long?> {
    val fallbackName = uri.lastPathSegment ?: "Documento"
    val projection = arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE)

    return runCatching {
        context.contentResolver.query(uri, projection, null, null, null)?.use { cursor ->
            if (cursor.moveToFirst()) {
                val nameIndex = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                val sizeIndex = cursor.getColumnIndex(OpenableColumns.SIZE)
                val name = if (nameIndex >= 0) cursor.getString(nameIndex) else null
                val size = if (sizeIndex >= 0 && !cursor.isNull(sizeIndex)) {
                    cursor.getLong(sizeIndex)
                } else {
                    null
                }
                (name ?: fallbackName) to size
            } else {
                null
            }
        }
    }.getOrNull() ?: (fallbackName to null)
}

private fun isKdbxFile(displayName: String): Boolean {
    val normalized = displayName.lowercase(Locale.ROOT)
    return normalized.endsWith(".kdb") || normalized.endsWith(".kdbx")
}

internal fun formatBytes(sizeBytes: Long?): String {
    if (sizeBytes == null || sizeBytes < 0) return "Tamaño desconocido"
    if (sizeBytes < 1024) return "${sizeBytes} B"

    val units = listOf("KiB", "MiB", "GiB", "TiB")
    var value = sizeBytes.toDouble()
    var unitIndex = -1
    do {
        value /= 1024.0
        unitIndex += 1
    } while (value >= 1024.0 && unitIndex < units.lastIndex)

    return String.format(Locale.ROOT, "%.1f %s", value, units[unitIndex])
}
