import { StatusBar } from 'expo-status-bar';
import { useEffect, useState } from 'react';
import { StyleSheet, Text, View } from 'react-native';

// Web (docker compose) : "/api" — Téléphone : http://<IP-de-ton-PC>:8080/api (voir .env)
const API_URL = process.env.EXPO_PUBLIC_API_URL ?? 'http://localhost:8080/api';

export default function App() {
  const [status, setStatus] = useState('Connexion à l’API…');

  useEffect(() => {
    fetch(`${API_URL}/health`)
      .then((res) => res.json())
      .then((data) => setStatus(`API : ${data.api} · Base de données : ${data.db}`))
      .catch(() => setStatus(`API injoignable (${API_URL})`));
  }, []);

  return (
    <View style={styles.container}>
      <Text style={styles.title}>Kineline</Text>
      <Text>{status}</Text>
      <StatusBar style="auto" />
    </View>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1, alignItems: 'center', justifyContent: 'center', gap: 8 },
  title: { fontSize: 28, fontWeight: 'bold' },
});
