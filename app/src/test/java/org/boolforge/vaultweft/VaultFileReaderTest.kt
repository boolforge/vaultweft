package org.boolforge.vaultweft

import java.io.ByteArrayInputStream
import java.io.IOException
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Test

class VaultFileReaderTest {
    @Test
    fun readsAStreamWithinItsLimit() {
        val expected = ByteArray(64 * 1024) { (it % 251).toByte() }
        val actual = readBounded(ByteArrayInputStream(expected), expected.size)
        assertArrayEquals(expected, actual)
    }

    @Test
    fun rejectsAnInputThatExceedsItsLimit() {
        val failure = runCatching {
            readBounded(ByteArrayInputStream(byteArrayOf(1, 2, 3)), 2)
        }.exceptionOrNull()

        assertEquals(IOException::class.java, failure?.javaClass)
    }

    @Test
    fun acceptsAnEmptyStreamAtZeroLimit() {
        assertArrayEquals(ByteArray(0), readBounded(ByteArrayInputStream(ByteArray(0)), 0))
    }
}
