package com.nitrome.game
{
   import flash.display.MovieClip;
   import flash.media.SoundChannel;
   import flash.media.SoundTransform;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1977")]
   public class SoundManager extends SoundManagerSuper
   {
      
      public static const MENU:int = 0;
      
      public static const GAME:int = 1;
      
      public var shot:MovieClip;
      
      public var chop:MovieClip;
      
      public var bang2:MovieClip;
      
      public var oishii:MovieClip;
      
      public var coins:MovieClip;
      
      public var sword2:MovieClip;
      
      protected const GAME_VOLUME:Number = 1;
      
      public var yatta:MovieClip;
      
      public var sword1:MovieClip;
      
      public var alert:MovieClip;
      
      public var smithdie:MovieClip;
      
      public var aiiee:MovieClip;
      
      public var star_hit:MovieClip;
      
      public var ticker_alert:MovieClip;
      
      public var cough:MovieClip;
      
      public var electric:MovieClip;
      
      public var tang:MovieClip;
      
      public var jump:MovieClip;
      
      public var smithhit:MovieClip;
      
      protected const MENU_VOLUME:Number = 1;
      
      public var wom:MovieClip;
      
      public var bang1:MovieClip;
      
      public var bang4:MovieClip;
      
      public var bang3:MovieClip;
      
      public function SoundManager()
      {
         super();
         NitromeGame.sound_manager = this;
         music_sounds.push(new MenuMusic());
         music_sounds.push(new GameMusic());
         transforms.push(new SoundTransform(this.MENU_VOLUME,0));
         transforms.push(new SoundTransform(this.GAME_VOLUME,0));
         channels.push(new SoundChannel());
         channels.push(new SoundChannel());
         volumes.push(this.MENU_VOLUME);
         volumes.push(this.GAME_VOLUME);
         music_type = uint.MAX_VALUE;
      }
   }
}

