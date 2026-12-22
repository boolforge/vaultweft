package org.boolforge.vaultweft

import android.content.Context
import android.net.Uri
import android.os.Bundle
import android.provider.OpenableColumns
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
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
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.LifecycleOwner
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.IOException
import java.util.Locale

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent { VaultweftApp() }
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
    val scope = rememberCoroutineScope()
    var selectedDocument by remember { mutableStateOf<SelectedDocument?>(null) }
    var selectedKeyfile by remember { mutableStateOf<SelectedDocument?>(null) }
    var masterPassword by remember { mutableStateOf("") }
    var isOpening by remember { mutableStateOf(false) }
    var session by remember { mutableStateOf<VaultSession?>(null) }
    var entries by remember { mutableStateOf<List<EntrySummary>>(emptyList()) }
    var errorMessage by remember { mutableStateOf<String?>(null) }
    var revealedEntryId by remember { mutableStateOf<String?>(null) }
    var revealedPassword by remember { mutableStateOf<String?>(null) }
    var revealingEntryId by remember { mutableStateOf<String?>(null) }

    val openDatabase = rememberLauncherForActivityResult(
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
            errorMessage = null
        }
    }
    val openKeyfile = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            val metadata = queryDocumentMetadata(context, uri)
            selectedKeyfile = SelectedDocument(
                uri = uri,
                displayName = metadata.first,
                sizeBytes = metadata.second,
                looksLikeKdbx = false,
            )
            errorMessage = null
        }
    }

    DisposableEffect(session) {
        onDispose { session?.close() }
    }

    LaunchedEffect(revealedEntryId, revealedPassword) {
        if (revealedPassword != null) {
            delay(30_000)
            revealedPassword = null
            revealedEntryId = null
        }
    }

    fun lockVault() {
        session = null
        entries = emptyList()
        masterPassword = ""
        revealedEntryId = null
        revealedPassword = null
        revealingEntryId = null
    }

    // Fail closed when the Activity leaves the foreground. This also covers
    // screen-off and task switching; the session is never restored from state.
    val lifecycleOwner = context as? LifecycleOwner
    DisposableEffect(lifecycleOwner) {
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_STOP) lockVault()
        }
        lifecycleOwner?.lifecycle?.addObserver(observer)
        onDispose { lifecycleOwner?.lifecycle?.removeObserver(observer) }
    }

    fun unlockVault() {
        val document = selectedDocument ?: return
        val passwordForAttempt = masterPassword
        val keyfileForAttempt = selectedKeyfile
        masterPassword = ""
        errorMessage = null
        revealedEntryId = null
        revealedPassword = null
        session = null
        entries = emptyList()
        isOpening = true

        scope.launch {
            var candidate: VaultSession? = null
            try {
                val opened = withContext(Dispatchers.IO) {
                    openVaultFromDocuments(
                        context = context,
                        databaseUri = document.uri,
                        keyfileUri = keyfileForAttempt?.uri,
                        password = passwordForAttempt,
                    )
                }
                candidate = opened
                val loadedEntries = withContext(Dispatchers.IO) {
                    opened.listEntries()
                }
                // A backgrounded Activity must not become unlocked when a
                // slow native open finishes after the lifecycle lock event.
                if (lifecycleOwner?.lifecycle?.currentState?.isAtLeast(Lifecycle.State.STARTED) != true) {
                    opened.close()
                    return@launch
                }
                session = opened
                entries = loadedEntries
            } catch (cancelled: CancellationException) {
                candidate?.close()
                throw cancelled
            } catch (failure: Exception) {
                candidate?.close()
                errorMessage = when (failure) {
                    is VaultFfiException.InvalidDatabase ->
                        "No se pudo abrir la bóveda. Comprueba el archivo, la contraseña y el archivo de clave."
                    is IOException -> failure.message ?: "No se pudo leer el archivo."
                    else -> "No se pudo abrir la bóveda. El archivo puede estar dañado o las credenciales no coinciden."
                }
            } finally {
                isOpening = false
            }
        }
    }

    BackHandler(enabled = session != null) { lockVault() }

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
                verticalArrangement = Arrangement.spacedBy(20.dp),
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

                if (session == null) {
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
                                text = "Motor de bóveda",
                                style = MaterialTheme.typography.titleLarge,
                                fontWeight = FontWeight.SemiBold,
                            )
                            Text(
                                text = "El motor Rust abre KDB/KDBX 3 y 4. La lectura, el descifrado y la gestión de campos se delegan al motor KeePass upstream.",
                                style = MaterialTheme.typography.bodyLarge,
                            )
                            Text(
                                text = "Los archivos se leen mediante SAF con límites de tamaño. Las credenciales y las copias temporales se limpian al terminar la apertura.",
                                style = MaterialTheme.typography.bodyMedium,
                                color = Color(0xFFB2DFDB),
                            )
                        }
                    }

                    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        Text(
                            text = "Abrir base de datos",
                            style = MaterialTheme.typography.titleLarge,
                            fontWeight = FontWeight.SemiBold,
                        )
                        Button(
                            onClick = { openDatabase.launch(arrayOf("*/*")) },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 54.dp),
                            enabled = !isOpening,
                        ) {
                            Text("Seleccionar archivo KDB / KDBX", fontSize = 16.sp)
                        }
                        selectedDocument?.let { document ->
                            Text(
                                text = document.displayName + " · " + formatBytes(document.sizeBytes),
                                color = Color(0xFFB2DFDB),
                                style = MaterialTheme.typography.bodyMedium,
                            )
                            Text(
                                text = if (document.looksLikeKdbx) "Extensión reconocida." else "Se validará el contenido real del archivo.",
                                color = Color(0xFFBDBDBD),
                                style = MaterialTheme.typography.bodySmall,
                            )
                        }

                        Button(
                            onClick = { openKeyfile.launch(arrayOf("*/*")) },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 50.dp),
                            enabled = !isOpening,
                        ) {
                            Text(if (selectedKeyfile == null) "Añadir archivo de clave (opcional)" else "Cambiar archivo de clave")
                        }
                        selectedKeyfile?.let { keyfile ->
                            Text(
                                text = "Clave: " + keyfile.displayName,
                                color = Color(0xFFB2DFDB),
                                style = MaterialTheme.typography.bodySmall,
                            )
                            TextButton(onClick = { selectedKeyfile = null }, enabled = !isOpening) {
                                Text("Quitar archivo de clave")
                            }
                        }

                        OutlinedTextField(
                            value = masterPassword,
                            onValueChange = { masterPassword = it },
                            modifier = Modifier.fillMaxWidth(),
                            label = { Text("Contraseña maestra") },
                            singleLine = true,
                            enabled = !isOpening,
                            visualTransformation = PasswordVisualTransformation(),
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
                        )

                        Button(
                            onClick = { unlockVault() },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 56.dp),
                            enabled = selectedDocument != null && !isOpening,
                        ) {
                            Text(if (isOpening) "Abriendo bóveda…" else "Desbloquear bóveda")
                        }
                        Text(
                            text = "Límite de lectura: 128 MiB para la base y 1 MiB para el archivo de clave. No se conserva la contraseña en el estado restaurable de Android.",
                            style = MaterialTheme.typography.bodySmall,
                            color = Color(0xFF9E9E9E),
                        )
                    }
                } else {
                    val activeSession = session
                    Card(
                        modifier = Modifier.fillMaxWidth(),
                        colors = CardDefaults.cardColors(containerColor = Color(0xFF0A1715)),
                        border = BorderStroke(1.dp, Color(0xFF80CBC4)),
                    ) {
                        Column(
                            modifier = Modifier.padding(20.dp),
                            verticalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            Text(
                                text = "Bóveda desbloqueada",
                                style = MaterialTheme.typography.titleLarge,
                                fontWeight = FontWeight.SemiBold,
                                color = Color(0xFF80CBC4),
                            )
                            Text(
                                text = selectedDocument?.displayName ?: "Base de datos",
                                style = MaterialTheme.typography.bodyLarge,
                            )
                            Text(
                                text = "${entries.size} entradas",
                                style = MaterialTheme.typography.bodyMedium,
                                color = Color(0xFFBDBDBD),
                            )
                            Button(
                                onClick = { lockVault() },
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Text("Bloquear y cerrar la bóveda")
                            }
                        }
                    }

                    Text(
                        text = "Entradas",
                        style = MaterialTheme.typography.titleLarge,
                        fontWeight = FontWeight.SemiBold,
                    )
                    if (entries.isEmpty()) {
                        Text("La base se ha abierto correctamente y no contiene entradas visibles.")
                    } else {
                        LazyColumn(
                            modifier = Modifier
                                .fillMaxWidth()
                                .heightIn(min = 120.dp, max = 520.dp),
                            verticalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            items(entries, key = { it.id }) { entry ->
                                Card(
                                    modifier = Modifier.fillMaxWidth(),
                                    colors = CardDefaults.cardColors(containerColor = Color(0xFF101010)),
                                    border = BorderStroke(1.dp, Color(0xFF383838)),
                                ) {
                                    Column(
                                        modifier = Modifier.padding(16.dp),
                                        verticalArrangement = Arrangement.spacedBy(6.dp),
                                    ) {
                                        Text(
                                            text = entry.title?.takeIf { it.isNotBlank() } ?: "(Sin título)",
                                            style = MaterialTheme.typography.titleMedium,
                                            fontWeight = FontWeight.SemiBold,
                                        )
                                        entry.username?.takeIf { it.isNotBlank() }?.let {
                                            Text("Usuario: $it", style = MaterialTheme.typography.bodyMedium)
                                        }
                                        entry.url?.takeIf { it.isNotBlank() }?.let {
                                            Text(it, style = MaterialTheme.typography.bodySmall, color = Color(0xFFB2DFDB))
                                        }
                                        Text(
                                            text = entry.groupPath,
                                            style = MaterialTheme.typography.bodySmall,
                                            color = Color(0xFF9E9E9E),
                                        )

                                        if (entry.hasPassword) {
                                            if (revealedEntryId == entry.id && revealedPassword != null) {
                                                Text(
                                                    text = "Contraseña: $revealedPassword",
                                                    style = MaterialTheme.typography.bodyMedium,
                                                    color = Color(0xFFFFE082),
                                                )
                                                TextButton(onClick = {
                                                    revealedPassword = null
                                                    revealedEntryId = null
                                                }) {
                                                    Text("Ocultar contraseña")
                                                }
                                            } else {
                                                TextButton(
                                                    enabled = revealingEntryId != entry.id,
                                                    onClick = {
                                                        val vault = activeSession ?: return@TextButton
                                                        revealingEntryId = entry.id
                                                        scope.launch {
                                                            try {
                                                                val secret = withContext(Dispatchers.IO) {
                                                                    readEntryPassword(vault, entry.id)
                                                                }
                                                                // Do not repopulate secret UI state if the Activity was
                                                                // backgrounded or the vault was locked during native I/O.
                                                                if (
                                                                    lifecycleOwner?.lifecycle?.currentState?.isAtLeast(Lifecycle.State.STARTED) == true &&
                                                                    session === vault
                                                                ) {
                                                                    revealedEntryId = entry.id
                                                                    revealedPassword = secret
                                                                }
                                                            } catch (cancelled: CancellationException) {
                                                                throw cancelled
                                                            } catch (failure: Exception) {
                                                                if (
                                                                    lifecycleOwner?.lifecycle?.currentState?.isAtLeast(Lifecycle.State.STARTED) == true &&
                                                                    session === vault
                                                                ) {
                                                                    errorMessage = "No se pudo recuperar el secreto de esta entrada."
                                                                }
                                                            } finally {
                                                                revealingEntryId = null
                                                            }
                                                        }
                                                    },
                                                ) {
                                                    Text(if (revealingEntryId == entry.id) "Recuperando…" else "Mostrar contraseña")
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                errorMessage?.let { message ->
                    Card(
                        modifier = Modifier.fillMaxWidth(),
                        colors = CardDefaults.cardColors(containerColor = Color(0xFF2A1010)),
                        border = BorderStroke(1.dp, Color(0xFF8E3B3B)),
                    ) {
                        Text(
                            text = message,
                            modifier = Modifier.padding(16.dp),
                            color = Color(0xFFFFCDD2),
                            style = MaterialTheme.typography.bodyMedium,
                        )
                    }
                }

                Spacer(modifier = Modifier.heightIn(min = 8.dp))
                Text(
                    text = "El motor no escribe ni modifica la base de datos. El cierre de la bóveda libera la sesión Rust y sus buffers protegidos.",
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
                val size = if (sizeIndex >= 0 && !cursor.isNull(sizeIndex)) cursor.getLong(sizeIndex) else null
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
