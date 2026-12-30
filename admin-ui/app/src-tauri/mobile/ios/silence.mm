// iOS gives an app time in the background without end only for a few uses,
// and playing sound is the one that fits a program that listens for changes.
// Apple's App Store does not allow it for this; the app is not there. To
// take it out: this file, its two calls in background.mm and `audio` in
// Info.ios.plist. Syncing then runs for the turns iOS gives by itself.
@implementation LososSilence

// A second of silence, as a WAV file.
+ (NSData *)second {
  uint32_t rate = 8000, size = rate * 2, whole = size + 36, part = 16, bytes = rate * 2;
  uint16_t plain = 1, one = 1, block = 2, bits = 16;
  NSMutableData *file = [NSMutableData dataWithBytes:"RIFF" length:4];
  [file appendBytes:&whole length:4];
  [file appendBytes:"WAVEfmt " length:8];
  [file appendBytes:&part length:4];
  [file appendBytes:&plain length:2];
  [file appendBytes:&one length:2];
  [file appendBytes:&rate length:4];
  [file appendBytes:&bytes length:4];
  [file appendBytes:&block length:2];
  [file appendBytes:&bits length:2];
  [file appendBytes:"data" length:4];
  [file appendBytes:&size length:4];
  [file increaseLengthBy:size];
  return file;
}

+ (AVAudioPlayer *)player {
  static AVAudioPlayer *player;
  if (!player) {
    player = [[AVAudioPlayer alloc] initWithData:[self second] error:nil];
    player.numberOfLoops = -1;
  }
  return player;
}

// Mixed with whatever else plays, which goes on as loud as it was. Called
// again while it plays it does nothing, and after a phone call it goes on.
+ (void)play {
  if ([self player].playing) return;
  AVAudioSession *session = AVAudioSession.sharedInstance;
  // A call in LosOS Chat holds the microphone, and keeps the app running.
  if ([session.category isEqual:AVAudioSessionCategoryPlayAndRecord]) return;
  [session setCategory:AVAudioSessionCategoryPlayback
           withOptions:AVAudioSessionCategoryOptionMixWithOthers
                 error:nil];
  [session setActive:YES error:nil];
  [[self player] play];
}

+ (void)stop {
  if (![self player].playing) return;
  [[self player] stop];
  [AVAudioSession.sharedInstance setActive:NO error:nil];
  // As a page expects it that plays or records in the open app.
  [AVAudioSession.sharedInstance setCategory:AVAudioSessionCategorySoloAmbient error:nil];
}

@end
