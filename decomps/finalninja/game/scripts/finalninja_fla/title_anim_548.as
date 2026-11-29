package finalninja_fla
{
   import com.nitrome.game.SoundManager;
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2054")]
   public dynamic class title_anim_548 extends MovieClip
   {
      
      public function title_anim_548()
      {
         super();
         addFrameScript(72,this.frame73);
      }
      
      internal function frame73() : *
      {
         NitromeGame.sound_manager.playMusicFadeIn(SoundManager.MENU);
         NitromeGame.timeline.gotoAndStop("title_screen");
         stop();
      }
   }
}

