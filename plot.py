import matplotlib.pyplot as plt
import csv

lengths, linear, bbst, trie, hashmap = [], [], [], [], []

with open("results/results_A.csv") as f:
    reader = csv.DictReader(f)
    for row in reader:
        lengths.append(int(row["text_length"]))
        linear.append(float(row["linear"]))
        bbst.append(float(row["bbst"]))
        trie.append(float(row["trie"]))
        hashmap.append(float(row["hashmap"]))

plt.figure(figsize=(10, 6))
plt.plot(lengths, linear, 'o-', label='Linear')
plt.plot(lengths, bbst, 's-', label='BBST')
plt.plot(lengths, trie, '^-', label='Trie')
plt.plot(lengths, hashmap, 'D-', label='HashMap')
plt.xlabel('Text length (words)')
plt.ylabel('Spell check time (s)')
plt.title('Spell Checker Performance Comparison')
plt.legend()
plt.grid(True, linestyle='--', alpha=0.7)
plt.tight_layout()
plt.savefig('results/plot_A.png', dpi=150)
plt.show()