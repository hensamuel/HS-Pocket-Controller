package br.com.hspocketcontroller

import java.nio.ByteBuffer
import javax.crypto.Cipher
import javax.crypto.Mac
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.SecretKeySpec

// HPC2: cada mensagem é um estado completo, com contador autenticado implícito.
data class PadState(val buttons: Int = 0, val lx: Int = 0, val ly: Int = 0, val rx: Int = 0, val ry: Int = 0, val lt: Int = 0, val rt: Int = 0) {
    fun encode(): ByteArray = ByteBuffer.allocate(16).putInt(buttons).putShort(lx.toShort()).putShort(ly.toShort()).putShort(rx.toShort()).putShort(ry.toShort()).putShort(lt.toShort()).putShort(rt.toShort()).array()
}
object Protocol {
    val magic = byteArrayOf(72, 80, 67, 50)
    fun token(s: String): ByteArray {
        val clean = s.filterNot { it.isWhitespace() || it == '-' }
        require(clean.length == 64 && clean.all { it in "0123456789abcdefABCDEF" }) { "Código de conexão inválido" }
        return ByteArray(32) { clean.substring(it*2,it*2+2).toInt(16).toByte() }
    }
    fun key(token: ByteArray, challenge: ByteArray, direction: String): ByteArray {
        val mac = Mac.getInstance("HmacSHA256")
        mac.init(SecretKeySpec(token,"HmacSHA256"))
        return mac.doFinal(challenge + "HPC2/$direction".toByteArray(Charsets.US_ASCII))
    }
    fun crypt(key: ByteArray, seq: Long, data: ByteArray, encrypt: Boolean): ByteArray {
        val nonce = ByteBuffer.allocate(12).putInt(0).putLong(seq).array()
        val c = Cipher.getInstance("AES/GCM/NoPadding")
        c.init(if (encrypt) Cipher.ENCRYPT_MODE else Cipher.DECRYPT_MODE, SecretKeySpec(key,"AES"), GCMParameterSpec(128,nonce))
        return c.doFinal(data)
    }
}
