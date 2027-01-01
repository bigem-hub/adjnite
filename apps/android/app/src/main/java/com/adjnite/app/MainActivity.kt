package com.adjnite.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.adjnite.app.ui.theme.Accent
import com.adjnite.app.ui.theme.AccentSoft
import com.adjnite.app.ui.theme.Bg
import com.adjnite.app.ui.theme.BgSubtle
import com.adjnite.app.ui.theme.Border
import com.adjnite.app.ui.theme.Ink
import com.adjnite.app.ui.theme.InkMuted
import com.adjnite.app.ui.theme.SurfaceColor
import com.adjnite.app.ui.theme.AdjniteTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            AdjniteTheme {
                AdjniteApp()
            }
        }
    }
}

private data class NavItem(val label: String, val glyph: String)

@Composable
fun AdjniteApp() {
    val items = listOf(
        NavItem("Today", "•"),
        NavItem("Plan", "◦"),
        NavItem("Check-in", "+"),
        NavItem("Settings", "⚙")
    )
    var selected by rememberSaveable { mutableIntStateOf(0) }

    Scaffold(
        containerColor = Bg,
        bottomBar = {
            NavigationBar(containerColor = SurfaceColor, tonalElevation = 0.dp) {
                items.forEachIndexed { index, item ->
                    NavigationBarItem(
                        selected = selected == index,
                        onClick = { selected = index },
                        icon = { Text(item.glyph, fontSize = 16.sp, fontWeight = FontWeight.SemiBold) },
                        label = { Text(item.label, maxLines = 1, overflow = TextOverflow.Ellipsis) },
                        colors = NavigationBarItemDefaults.colors(
                            selectedIconColor = Accent,
                            selectedTextColor = Accent,
                            indicatorColor = AccentSoft,
                            unselectedIconColor = InkMuted,
                            unselectedTextColor = InkMuted
                        )
                    )
                }
            }
        }
    ) { inner ->
        when (selected) {
            0 -> TodayScreen(Modifier.padding(inner))
            1 -> PlanScreen(Modifier.padding(inner))
            2 -> CheckInScreen(Modifier.padding(inner))
            else -> SettingsScreen(Modifier.padding(inner))
        }
    }
}

@Composable
private fun TodayScreen(modifier: Modifier = Modifier) {
    val tasks = listOf(
        "Write one page in journal" to "from: journal habit",
        "30-minute morning walk" to "from: health goal",
        "Review weekly budget" to "from: money plan"
    )
    ScreenScaffold(
        modifier = modifier,
        eyebrow = "today",
        title = "a good day, one step at a time.",
        intro = "adjnite turns what you already wrote into a plan you can follow."
    ) {
        Card(
            colors = CardDefaults.cardColors(containerColor = SurfaceColor),
            shape = RoundedCornerShape(20.dp),
            modifier = Modifier.fillMaxWidth()
        ) {
            Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
                Text("Today's next steps", style = MaterialTheme.typography.titleMedium, color = Ink)
                tasks.forEach { (title, source) ->
                    Row(verticalAlignment = Alignment.Top) {
                        Box(
                            Modifier
                                .padding(top = 5.dp)
                                .size(10.dp)
                                .clip(CircleShape)
                                .background(Accent)
                        )
                        Spacer(Modifier.width(12.dp))
                        Column {
                            Text(title, color = Ink, fontWeight = FontWeight.Medium)
                            Text(source, color = InkMuted, style = MaterialTheme.typography.bodySmall)
                        }
                    }
                }
                Button(
                    onClick = { /* local placeholder action */ },
                    colors = ButtonDefaults.buttonColors(containerColor = Accent, contentColor = Color.White),
                    shape = RoundedCornerShape(999.dp)
                ) {
                    Text("Mark day started")
                }
            }
        }
        QuoteCard()
    }
}

@Composable
private fun PlanScreen(modifier: Modifier = Modifier) {
    val goals = listOf(
        Triple("Health", "Run 3 mornings a week", "On track"),
        Triple("Work", "Ship the side project", "Needs a slot"),
        Triple("Money", "Save a little every month", "Steady")
    )
    ScreenScaffold(
        modifier = modifier,
        eyebrow = "plan",
        title = "your year, broken into doable pieces.",
        intro = "goals become quarters, weeks, and today's next step."
    ) {
        goals.forEach { (area, goal, status) ->
            Card(
                colors = CardDefaults.cardColors(containerColor = SurfaceColor),
                shape = RoundedCornerShape(18.dp),
                modifier = Modifier.fillMaxWidth()
            ) {
                Column(Modifier.padding(18.dp)) {
                    Text(area.uppercase(), color = Accent, style = MaterialTheme.typography.labelSmall, letterSpacing = 1.2.sp)
                    Spacer(Modifier.height(6.dp))
                    Text(goal, color = Ink, style = MaterialTheme.typography.titleMedium)
                    Spacer(Modifier.height(6.dp))
                    Text(status, color = InkMuted, style = MaterialTheme.typography.bodySmall)
                }
            }
            Spacer(Modifier.height(12.dp))
        }
    }
}

@Composable
private fun CheckInScreen(modifier: Modifier = Modifier) {
    ScreenScaffold(
        modifier = modifier,
        eyebrow = "check-in",
        title = "how did today go?",
        intro = "quick check-ins keep the plan honest. no streak pressure."
    ) {
        Card(
            colors = CardDefaults.cardColors(containerColor = SurfaceColor),
            shape = RoundedCornerShape(20.dp),
            modifier = Modifier.fillMaxWidth()
        ) {
            Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text("Pick one", color = Ink, style = MaterialTheme.typography.titleMedium)
                listOf("I did it", "Partly", "Not today", "Skip / rest day").forEach { label ->
                    OutlinedButton(
                        onClick = { /* local placeholder action */ },
                        modifier = Modifier.fillMaxWidth(),
                        shape = RoundedCornerShape(14.dp)
                    ) {
                        Text(label, color = Ink)
                    }
                }
                Text(
                    "Check-ins will sync through the adjnite API when connected.",
                    color = InkMuted,
                    style = MaterialTheme.typography.bodySmall
                )
            }
        }
    }
}

@Composable
private fun SettingsScreen(modifier: Modifier = Modifier) {
    ScreenScaffold(
        modifier = modifier,
        eyebrow = "settings",
        title = "private by default.",
        intro = "you choose what to connect. export and delete controls belong here."
    ) {
        InfoRow("Account", "Sign-in connects to the adjnite API (not configured in this build).")
        InfoRow("Data", "Export and delete actions are planned. No fake data is shown.")
        InfoRow("API", "Base URL: ${BuildConfig.API_BASE_URL}")
        InfoRow("Version", "adjnite Android ${BuildConfig.VERSION_NAME}")
    }
}

@Composable
private fun ScreenScaffold(
    modifier: Modifier = Modifier,
    eyebrow: String,
    title: String,
    intro: String,
    content: @Composable () -> Unit
) {
    Column(
        modifier
            .fillMaxSize()
            .background(Bg)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 20.dp)
    ) {
        Text("adjnite", color = Ink, fontWeight = FontWeight.SemiBold, letterSpacing = 0.2.sp)
        Spacer(Modifier.height(28.dp))
        Text(eyebrow, color = InkMuted, style = MaterialTheme.typography.labelLarge)
        Spacer(Modifier.height(10.dp))
        Text(title, color = Ink, style = MaterialTheme.typography.headlineMedium, lineHeight = 38.sp)
        Spacer(Modifier.height(12.dp))
        Text(intro, color = InkMuted, style = MaterialTheme.typography.bodyLarge)
        Spacer(Modifier.height(24.dp))
        content()
        Spacer(Modifier.height(24.dp))
    }
}

@Composable
private fun QuoteCard() {
    Card(
        colors = CardDefaults.cardColors(containerColor = BgSubtle),
        shape = RoundedCornerShape(18.dp),
        modifier = Modifier.fillMaxWidth()
    ) {
        Column(Modifier.padding(18.dp)) {
            Text("made from your life", color = Accent, style = MaterialTheme.typography.labelMedium)
            Spacer(Modifier.height(8.dp))
            Text(
                "Connect notes, journal, habits, or a calendar when you're ready. adjnite will keep the plan grounded in what you wrote.",
                color = InkMuted,
                style = MaterialTheme.typography.bodyMedium
            )
        }
    }
}

@Composable
private fun InfoRow(label: String, value: String) {
    Card(
        colors = CardDefaults.cardColors(containerColor = SurfaceColor),
        shape = RoundedCornerShape(16.dp),
        modifier = Modifier.fillMaxWidth()
    ) {
        Column(Modifier.padding(16.dp)) {
            Text(label, color = Ink, fontWeight = FontWeight.Medium)
            Spacer(Modifier.height(4.dp))
            Text(value, color = InkMuted, style = MaterialTheme.typography.bodyMedium)
        }
    }
    Spacer(Modifier.height(10.dp))
}
