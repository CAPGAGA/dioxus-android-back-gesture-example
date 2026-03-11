package dev.dioxus.main

import android.os.Bundle
import androidx.activity.OnBackPressedCallback
import com.example.Ecoyum.BuildConfig

typealias BuildConfig = BuildConfig

class MainActivity : WryActivity() {

    private external fun onBack()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val callback: OnBackPressedCallback = object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                onBack()
            }
        }
        onBackPressedDispatcher.addCallback(this, callback)
    }
}