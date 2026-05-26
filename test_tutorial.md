# Tutoriel: Tests en Rust et Bevy - Guide Complet pour Débutants

## 1. LES BASES DES TESTS EN RUST

### Concept Simple
Un test en Rust est juste une fonction normale avec l'attribut `#[test]`.

```rust
#[test]
fn mon_premier_test() {
    // Le code du test
    assert!(true);  // Doit être vrai pour que le test passe
}
```

### Structure d'un Test: AAA (Arrange, Act, Assert)

```rust
#[test]
fn test_addition() {
    // ARRANGE (Préparer)
    let a = 2;
    let b = 3;
    
    // ACT (Agir)
    let resultat = a + b;
    
    // ASSERT (Vérifier)
    assert_eq!(resultat, 5);  // "assert equal" = vérifie l'égalité
}
```

### Les Macros d'Assertion

| Macro | Sens | Exemple |
|-------|------|---------|
| `assert!(condition)` | Vérifie que c'est true | `assert!(player.alive)` |
| `assert_eq!(a, b)` | Vérifie l'égalité | `assert_eq!(score, 10)` |
| `assert_ne!(a, b)` | Vérifie l'inégalité | `assert_ne!(score, 0)` |

---

## 2. OÙ ÉCRIRE LES TESTS ?

### Option A: Tests Unitaires (INLINE dans le fichier)

Exemple avec votre fichier `score.rs`:

```rust
// Dans src/score.rs
use flappy_bird::*;
use bevy::prelude::*;

#[derive(Resource, Default)]
struct Score(u32);

// ... code normal ...

#[cfg(test)]  // Ce bloc n'est compilé QUE quand on run les tests
mod tests {
    use super::*;  // Importe tout du fichier parent

    #[test]
    fn test_score_starts_at_zero() {
        let score = Score::default();
        assert_eq!(score.0, 0);
    }

    #[test]
    fn test_score_can_increment() {
        let mut score = Score(0);
        score.0 += 1;
        assert_eq!(score.0, 1);
    }
}
```

**Comment ça marche:**
- `#[cfg(test)]` = "compile ce code SEULEMENT pendant les tests"
- `mod tests` = module de tests
- `use super::*` = importe depuis le fichier parent
- Les tests ignorent complètement ce module en production ✅

### Option B: Tests d'Intégration (Fichier séparé dans `tests/`)

Créez `tests/integration_score.rs`:

```rust
use bevy::prelude::*;
use flappy_bird::*;

#[test]
fn test_integration_score_system() {
    // Code du test d'intégration
}
```

---

## 3. EXEMPLE PRATIQUE: TESTS DU JOUEUR

### Test 1: Logique de Gravité (Pure Function)

```rust
// src/player.rs

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gravity_decreases_velocity() {
        // ARRANGE
        let mut velocity = 100.0;  // Vitesse positive (vers le haut)
        let gravity = 500.0;       // Force de gravité
        let delta_time = 0.1;      // 100 ms

        // ACT
        velocity -= gravity * delta_time;  // Applique la gravité

        // ASSERT
        assert_eq!(velocity, 50.0);
        // velocity = 100 - (500 * 0.1) = 100 - 50 = 50 ✓
    }

    #[test]
    fn test_gravity_makes_negative_velocity() {
        let mut velocity = 0.0;
        let gravity = 500.0;
        let delta_time = 0.2;

        velocity -= gravity * delta_time;

        assert!(velocity < 0.0);  // Doit être négatif (tombe)
    }

    #[test]
    fn test_jump_increases_velocity() {
        let mut velocity = -100.0;  // Tombe vers le bas
        let jump_force = 250.0;

        // ACT: Simuler le saut
        velocity = jump_force;

        assert_eq!(velocity, 250.0);
        assert!(velocity > 0.0);  // Doit être positif (vers le haut)
    }
}
```

### Comment Ça Marche ?
1. `let mut velocity = 100.0;` - Crée une variable pour tester
2. On applique la formule: `velocity -= gravity * delta_time`
3. On vérifie le résultat avec `assert_eq!`

C'est juste des maths ! 🧮

---

## 4. TESTS AVEC BEVY (Plus complexe)

### Le Problème
Bevy utilise des **systèmes** qui modifient des composants dans le monde. On ne peut pas les tester comme des fonctions pures.

### La Solution: Créer une Mini App

```rust
use bevy::prelude::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_player_spawn() {
        // ARRANGE: Créer une app Bevy minimale
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);  // Plugin minimum, pas de rendu
        
        // Ajouter les ressources et systèmes
        app.init_resource::<Score>();
        app.add_systems(Startup, spawn_player);

        // ACT: Faire tourner le jeu une fois
        app.update();

        // ASSERT: Vérifier que le joueur existe
        let player_count = app.world().query::<&Player>().iter().count();
        assert_eq!(player_count, 1);  // Un seul joueur doit exister
    }
}
```

**Explication:**
- `App::new()` - Crée une application Bevy vide
- `app.add_plugins(MinimalPlugins)` - Ajoute le minimum pour tourner (pas de graphiques)
- `app.init_resource::<Score>()` - Initialise une ressource
- `app.add_systems(Startup, spawn_player)` - Ajoute un système
- `app.update()` - Lance une frame du jeu
- `app.world().query::<&Player>()` - Interroge le monde pour trouver les joueurs

---

## 5. EXEMPLE RÉEL: TEST DU MOUVEMENT DU JOUEUR

```rust
#[test]
fn test_player_falls_with_gravity() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    
    // Ajouter les ressources temporelles (nécessaire pour Time)
    app.init_resource::<Time>();
    
    // Ajouter les systèmes de gravité
    app.add_systems(FixedUpdate, gravity);
    
    // Vérifier la position initiale
    let initial_y = app
        .world()
        .query::<&Transform>()
        .iter()
        .next()
        .map(|t| t.translation.y)
        .unwrap_or(0.0);

    // Exécuter plusieurs frames
    for _ in 0..10 {
        app.update();
    }

    // Vérifier que le joueur a chuté
    let final_y = app
        .world()
        .query::<&Transform>()
        .iter()
        .next()
        .map(|t| t.translation.y)
        .unwrap_or(0.0);

    assert!(final_y < initial_y);  // Doit être plus bas (y diminue)
}
```

---

## 6. EXÉCUTER LES TESTS

### Commande Basique
```bash
cargo test
```

**Résultat:**
```
running 3 tests
test test_gravity_decreases_velocity ... ok
test test_jump_increases_velocity ... ok
test test_gravity_makes_negative_velocity ... ok

test result: ok. 3 passed; 0 failed; 0 ignored
```

### Voir les Détails
```bash
cargo test -- --nocapture
```

Affiche tous les `println!` dans les tests.

### Exécuter UN seul test
```bash
cargo test test_gravity_decreases_velocity
```

### Tests Sequentiels (Important pour Bevy!)
```bash
cargo test -- --test-threads=1
```

Bevy peut avoir des conflits si les tests s'exécutent en parallèle.

---

## 7. ERREURS COURANTES & SOLUTIONS

### Erreur 1: Le test ne compile pas
```rust
error[E0433]: cannot find `Score` in this scope
```
**Solution:** Ajouter `use super::*;` au début du module tests

### Erreur 2: Resource introuvable
```rust
thread 'test_name' panicked at 'Called `Option::unwrap()` on a `None` value'
```
**Solution:** Initialiser la ressource
```rust
app.init_resource::<Score>();
```

### Erreur 3: Les tests tournent en parallèle et interfèrent
```rust
cargo test -- --test-threads=1  // Force 1 seul thread
```

---

## 8. BONNES PRATIQUES

✅ **À FAIRE:**
- Un test = Une chose à vérifier
- Noms descriptifs: `test_gravity_decreases_velocity`
- Utiliser AAA: Arrange, Act, Assert
- Tests rapides et indépendants

❌ **À ÉVITER:**
- Tests qui dépendent les uns des autres
- Tester l'affichage UI directement
- Tests trop complexes
- Tester du code externe (Bevy lui-même)

---

## 9. RÉSUMÉ RAPIDE

| Concept | Exemple |
|---------|---------|
| Test simple | `#[test] fn test_name() { assert_eq!(2+2, 4); }` |
| Où écrire | Inline: `#[cfg(test)] mod tests` |
| Importer | `use super::*;` |
| Vérifier | `assert!(x)`, `assert_eq!(x, y)` |
| Bevy | `let mut app = App::new(); app.update();` |
| Exécuter | `cargo test` |
| Bevy seulement | `cargo test -- --test-threads=1` |
