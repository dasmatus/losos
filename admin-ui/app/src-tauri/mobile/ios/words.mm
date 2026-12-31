@implementation LososWords

// The same words as admin-ui/tui/src/i18n/sync.rs.
+ (NSDictionary<NSString *, NSArray<NSString *> *> *)all {
  return @{
    @"name" : @[ @"LosOS Cloud sync", @"Synchronizácia LosOS Cloud", @"Abgleich mit LosOS Cloud" ],
    @"looking" : @[ @"Looking for changes", @"Hľadajú sa zmeny", @"Änderungen werden gesucht" ],
    @"working" : @[ @"Syncing, %ld of %ld", @"Synchronizuje sa, %ld z %ld", @"Abgleich läuft, %ld von %ld" ],
    @"synced" : @[ @"Up to date", @"Aktuálne", @"Aktuell" ],
    @"paused" : @[ @"Paused", @"Pozastavené", @"Angehalten" ],
    @"failed" : @[ @"Not syncing", @"Nesynchronizuje sa", @"Kein Abgleich" ],
    @"pause" : @[ @"Pause syncing", @"Pozastaviť synchronizáciu", @"Abgleich anhalten" ],
    @"resume" : @[ @"Resume syncing", @"Pokračovať v synchronizácii", @"Abgleich fortsetzen" ],
  };
}

+ (NSString *)say:(NSString *)name {
  NSString *language = NSLocale.preferredLanguages.firstObject ?: @"en";
  NSUInteger at = [language hasPrefix:@"sk"] ? 1 : [language hasPrefix:@"de"] ? 2 : 0;
  NSArray<NSString *> *said = [self all][name];
  return said ? said[at] : name;
}

@end
