package org.boolforge.vaultweft

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.nio.charset.StandardCharsets
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class NativeVaultInstrumentedTest {
    private fun fixture(name: String): ByteArray {
        val context = InstrumentationRegistry.getInstrumentation().context
        return context.assets.open(name).use { readBounded(it, MAX_DATABASE_BYTES) }
    }

    private fun openFixture(name: String): VaultSession {
        val data = fixture(name)
        val password = "demopass".toByteArray(StandardCharsets.UTF_8)
        try {
            return openVault(data, password)
        } finally {
            data.fill(0)
            password.fill(0)
        }
    }

    @Test
    fun loadsNativeLibraryAndOpensKdbx3Fixture() {
        val session = openFixture("test_db_with_password.kdbx")
        try {
            assertTrue(session.entryCount() > 0uL)
            assertFalse(session.listEntries().isEmpty())
        } finally {
            session.close()
        }
    }

    @Test
    fun opensKdbx41FixtureThroughTheAndroidNativeBridge() {
        val session = openFixture("test_db_kdbx41_features.kdbx")
        try {
            assertTrue(session.entryCount() > 0uL)
            assertFalse(session.listEntries().isEmpty())
        } finally {
            session.close()
        }
    }

    @Test
    fun rejectsAnIncorrectMasterPassword() {
        val data = fixture("test_db_with_password.kdbx")
        val password = "not-the-fixture-password".toByteArray(StandardCharsets.UTF_8)
        try {
            try {
                openVault(data, password).close()
                throw AssertionError("An incorrect master password was accepted")
            } catch (_: VaultFfiException.InvalidDatabase) {
                // Expected: the native KDBX engine rejects the credentials.
            }
        } finally {
            data.fill(0)
            password.fill(0)
        }
    }
}
