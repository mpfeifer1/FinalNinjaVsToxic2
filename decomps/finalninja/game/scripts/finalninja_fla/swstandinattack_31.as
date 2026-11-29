package finalninja_fla
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol232")]
   public dynamic class swstandinattack_31 extends MovieClip
   {
      
      public function swstandinattack_31()
      {
         super();
         addFrameScript(0,this.frame1,4,this.frame5);
      }
      
      internal function frame5() : *
      {
         NitromeGame.sound_manager.playSound("chop");
      }
      
      internal function frame1() : *
      {
         NitromeGame.sound_manager.playSound("sword2");
      }
   }
}

