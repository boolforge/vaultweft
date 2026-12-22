package org.boolforge.vaultweft

import org.junit.Assert.assertEquals
import org.junit.Test

class FormatBytesTest {
    @Test
    fun formatsBytesAndBinaryUnits() {
        assertEquals("0 B", formatBytes(0))
        assertEquals("512 B", formatBytes(512))
        assertEquals("1.0 KiB", formatBytes(1024))
        assertEquals("1.5 MiB", formatBytes(1_572_864))
    }

    @Test
    fun handlesUnknownAndInvalidSizes() {
        assertEquals("Tamaño desconocido", formatBytes(null))
        assertEquals("Tamaño desconocido", formatBytes(-1))
    }
}
