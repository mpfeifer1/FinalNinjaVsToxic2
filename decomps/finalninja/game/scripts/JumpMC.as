package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1531")]
   public dynamic class JumpMC extends MovieClip
   {
      
      public function JumpMC()
      {
         super();
         addFrameScript(11,this.frame12);
      }
      
      internal function frame12() : *
      {
         parent.removeChild(this);
         stop();
      }
   }
}

