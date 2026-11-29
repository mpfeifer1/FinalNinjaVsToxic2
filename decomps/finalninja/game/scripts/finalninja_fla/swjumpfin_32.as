package finalninja_fla
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol270")]
   public dynamic class swjumpfin_32 extends MovieClip
   {
      
      public function swjumpfin_32()
      {
         super();
         addFrameScript(6,this.frame7,21,this.frame22);
      }
      
      internal function frame7() : *
      {
         NitromeGame.sound_manager.playSound("sword1");
      }
      
      internal function frame22() : *
      {
         NitromeGame.sound_manager.playSound("chop");
      }
   }
}

